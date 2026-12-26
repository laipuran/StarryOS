// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use alloc::sync::Arc;
use core::{
    alloc::Layout,
    mem::offset_of,
    slice,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

use axcpu::uspace::UserContext;
use kspin::SpinNoIrq;
use linux_raw_sys::general::{SI_TKILL, SI_USER};
use starry_vm::VmMutPtr;

use super::ProcessSignalManager;
use crate::{
    DefaultSignalAction, PendingSignals, SignalAction, SignalActionFlags, SignalDisposition,
    SignalInfo, SignalOSAction, SignalSet, SignalStack, Signo,
    arch::{CompactMContext, SavedContext, UContext},
};

#[repr(C)]
struct SignalFrame {
    ucontext: UContext,
    siginfo: SignalInfo,
    saved: SavedContext,
}

const COMPACT_SIGNAL_FRAME_MAGIC: usize = 0x434f_4d50_4143_5453;
const DIRECT_TKILL_BIT: u64 = 1 << 8;
const DIRECT_PID_SHIFT: u64 = 16;
const DIRECT_PID_MASK: u64 = 0xffff_ffff;

#[repr(C, align(16))]
struct CompactSignalFrame {
    magic: usize,
    saved: SavedContext,
    sigmask: SignalSet,
    mcontext: CompactMContext,
}

enum Delivery {
    Full(SignalInfo),
    Direct(u64),
}

impl Delivery {
    fn signo(&self) -> Signo {
        match self {
            Self::Full(sig) => sig.signo(),
            Self::Direct(encoded) => decode_direct_signo(*encoded),
        }
    }
}

fn encode_direct(signo: Signo, code: i32, pid: u32) -> Option<u64> {
    let code_bit = if code == SI_USER as i32 {
        0
    } else if code == SI_TKILL as i32 {
        DIRECT_TKILL_BIT
    } else {
        return None;
    };
    if signo as u8 == 0 {
        return None;
    }
    Some(signo as u64 | code_bit | ((pid as u64 & DIRECT_PID_MASK) << DIRECT_PID_SHIFT))
}

fn decode_direct_signo(encoded: u64) -> Signo {
    Signo::from_repr((encoded & 0xff) as u8).unwrap()
}

fn decode_direct(encoded: u64) -> SignalInfo {
    let signo = decode_direct_signo(encoded);
    let code = if encoded & DIRECT_TKILL_BIT != 0 {
        SI_TKILL as i32
    } else {
        SI_USER as i32
    };
    let pid = ((encoded >> DIRECT_PID_SHIFT) & DIRECT_PID_MASK) as u32;
    SignalInfo::new_user(signo, code, pid)
}

/// Thread-level signal manager.
pub struct ThreadSignalManager {
    /// The process-level signal manager
    proc: Arc<ProcessSignalManager>,

    /// The pending signals
    pending: SpinNoIrq<PendingSignals>,
    /// The set of signals currently blocked from delivery.
    blocked: AtomicU64,
    /// The stack used by signal handlers
    stack: SpinNoIrq<SignalStack>,
    /// Thread-local hint for the pending queue below.
    possibly_has_signal: AtomicBool,

    /// Encoded signal queued for immediate self delivery. Zero when unused.
    direct: AtomicU64,
    /// Set by `rt_sigreturn` so the following user return skips checking for
    /// another pending signal.
    suppress_signal_check: AtomicBool,
}

impl ThreadSignalManager {
    pub fn new(tid: u32, proc: Arc<ProcessSignalManager>) -> Arc<Self> {
        let this = Arc::new(Self {
            proc: proc.clone(),

            pending: SpinNoIrq::new(PendingSignals::default()),
            blocked: AtomicU64::new(0),
            stack: SpinNoIrq::new(SignalStack::default()),
            possibly_has_signal: AtomicBool::new(false),
            direct: AtomicU64::new(0),
            suppress_signal_check: AtomicBool::new(false),
        });
        proc.children.lock().push((tid, Arc::downgrade(&this)));
        proc.thread_count.fetch_add(1, Ordering::AcqRel);
        this
    }

    /// Dequeues a signal from the thread's pending signals.
    #[must_use]
    pub fn dequeue_signal(&self, mask: &SignalSet) -> Option<SignalInfo> {
        let sig = {
            let mut pending = self.pending.lock();
            let sig = pending.dequeue_signal(mask);
            if pending.set.is_empty() {
                self.possibly_has_signal.store(false, Ordering::Release);
            }
            sig
        };
        sig.or_else(|| self.proc.dequeue_signal(mask))
    }

    pub fn process(&self) -> &Arc<ProcessSignalManager> {
        &self.proc
    }

    /// Returns whether the queue hint may indicate pending signals.
    pub fn may_have_pending(&self) -> bool {
        self.possibly_has_signal.load(Ordering::Relaxed)
    }

    /// Fast-path check for thread, process, or direct self-delivery hints.
    #[inline(always)]
    pub fn has_pending_hint(&self) -> bool {
        self.possibly_has_signal.load(Ordering::Relaxed)
            || self.proc.possibly_has_signal.load(Ordering::Relaxed)
            || self.direct.load(Ordering::Relaxed) != 0
    }

    /// Stores a simple self-generated signal for direct delivery on the next
    /// return to user space, avoiding the pending queue lock and siginfo copy.
    pub fn try_store_direct_signal(&self, signo: Signo, code: i32, pid: u32) -> bool {
        let Some(encoded) = encode_direct(signo, code, pid) else {
            return false;
        };
        // Only the owning thread stores here, before returning to user mode.
        if self.direct.load(Ordering::Relaxed) != 0 {
            return false;
        }
        self.direct.store(encoded, Ordering::Relaxed);
        true
    }

    /// Marks the next user return as coming from `rt_sigreturn`, which must
    /// skip pending-signal delivery.
    #[inline]
    pub fn block_next_signal(&self) {
        self.suppress_signal_check.store(true, Ordering::Relaxed);
    }

    /// Returns and clears the `rt_sigreturn` return marker.
    #[inline]
    pub fn unblock_next_signal(&self) -> bool {
        if !self.suppress_signal_check.load(Ordering::Relaxed) {
            return false;
        }
        self.suppress_signal_check.store(false, Ordering::Relaxed);
        true
    }

    #[cold]
    #[inline(never)]
    fn stash_direct(&self, encoded: u64) {
        let sig = decode_direct(encoded);
        if !self.possibly_has_signal.load(Ordering::Relaxed)
            && self.proc.possibly_has_signal.load(Ordering::Relaxed)
        {
            self.proc.put_pending(sig);
        } else {
            let mut pending = self.pending.lock();
            let enqueued = pending.put_signal(sig);
            if enqueued {
                self.possibly_has_signal.store(true, Ordering::Relaxed);
            }
        }
    }

    fn next_delivery(
        &self,
        mask: &SignalSet,
        delivered: &mut impl FnMut(&mut SignalInfo) -> bool,
    ) -> Option<Delivery> {
        let encoded = self.direct.load(Ordering::Relaxed);
        if encoded != 0 {
            let signo = decode_direct_signo(encoded);
            if mask.has(signo)
                && !self.possibly_has_signal.load(Ordering::Relaxed)
                && !self.proc.possibly_has_signal.load(Ordering::Relaxed)
            {
                self.direct.store(0, Ordering::Relaxed);
                if !self.possibly_has_signal.load(Ordering::Relaxed)
                    && !self.proc.possibly_has_signal.load(Ordering::Relaxed)
                {
                    return Some(Delivery::Direct(encoded));
                }
                self.stash_direct(encoded);
            } else {
                self.direct.store(0, Ordering::Relaxed);
                self.stash_direct(encoded);
            }
        }
        self.next_delivery_queued(mask, delivered)
    }

    #[cold]
    #[inline(never)]
    fn next_delivery_queued(
        &self,
        mask: &SignalSet,
        delivered: &mut impl FnMut(&mut SignalInfo) -> bool,
    ) -> Option<Delivery> {
        loop {
            let sig = if self.possibly_has_signal.load(Ordering::Relaxed) {
                let mut pending = self.pending.lock();
                let sig = pending.dequeue_signal(mask);
                if pending.set.is_empty() {
                    self.possibly_has_signal.store(false, Ordering::Relaxed);
                }
                sig
            } else {
                None
            };
            let mut sig = sig.or_else(|| self.proc.dequeue_signal(mask))?;
            if delivered(&mut sig) {
                return Some(Delivery::Full(sig));
            }
        }
    }

    pub fn handle_signal(
        &self,
        uctx: &mut UserContext,
        restore_blocked: SignalSet,
        sig: &SignalInfo,
        action: &SignalAction,
    ) -> Option<SignalOSAction> {
        let signo = sig.signo();
        debug!("Handle signal: {signo:?}");
        match action.disposition {
            SignalDisposition::Default => match signo.default_action() {
                DefaultSignalAction::Terminate => Some(SignalOSAction::Terminate),
                DefaultSignalAction::CoreDump => Some(SignalOSAction::CoreDump),
                DefaultSignalAction::Stop => Some(SignalOSAction::Stop),
                DefaultSignalAction::Ignore => None,
                DefaultSignalAction::Continue => Some(SignalOSAction::Continue),
            },
            SignalDisposition::Ignore => None,
            SignalDisposition::Handler(handler) => {
                let layout = Layout::new::<SignalFrame>();
                let sp = if action.flags.contains(SignalActionFlags::ONSTACK) {
                    let stack = self.stack.lock();
                    if stack.disabled() {
                        uctx.sp()
                    } else {
                        stack.sp + stack.size
                    }
                } else {
                    uctx.sp()
                };

                let aligned_sp = (sp - layout.size()) & !(layout.align() - 1);

                let frame_ptr = aligned_sp as *mut SignalFrame;
                if frame_ptr
                    .vm_write(SignalFrame {
                        ucontext: UContext::new(uctx, restore_blocked),
                        siginfo: sig.clone(),
                        saved: SavedContext::capture(uctx),
                    })
                    .is_err()
                {
                    return Some(SignalOSAction::CoreDump);
                }

                uctx.set_ip(handler as usize);
                uctx.set_sp(aligned_sp);
                uctx.set_arg0(signo as _);
                uctx.set_arg1(aligned_sp + offset_of!(SignalFrame, siginfo));
                uctx.set_arg2(aligned_sp + offset_of!(SignalFrame, ucontext));

                let restorer = action
                    .restorer
                    .map_or(self.proc.default_restorer, |f| f as _);
                #[cfg(target_arch = "x86_64")]
                {
                    let new_sp = uctx.sp() - 8;
                    if (new_sp as *mut usize).vm_write(restorer).is_err() {
                        return Some(SignalOSAction::CoreDump);
                    }
                    uctx.set_sp(new_sp);
                }
                #[cfg(not(target_arch = "x86_64"))]
                uctx.set_ra(restorer);

                let mut add_blocked = action.mask;
                if !action.flags.contains(SignalActionFlags::NODEFER) {
                    add_blocked.add(signo);
                }

                if action.flags.contains(SignalActionFlags::RESETHAND) {
                    self.proc
                        .actions
                        .lock()
                        .set_action(signo, SignalAction::default());
                }
                let blocked = self.blocked.load(Ordering::Relaxed);
                self.blocked
                    .store(blocked | add_blocked.bits(), Ordering::Relaxed);
                Some(SignalOSAction::Handler)
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn onstack_sp(&self, uctx: &UserContext) -> usize {
        let stack = self.stack.lock();
        if stack.disabled() {
            uctx.sp()
        } else {
            stack.sp + stack.size
        }
    }

    #[cold]
    #[inline(never)]
    fn reset_handler_on_entry(&self, signo: Signo) {
        self.proc
            .actions
            .lock()
            .set_action(signo, SignalAction::default());
    }

    #[cold]
    #[inline(never)]
    fn write_siginfo_frame(
        &self,
        uctx: &mut UserContext,
        restore_blocked: SignalSet,
        delivery: &Delivery,
        sp: usize,
        write_user: &mut impl FnMut(usize, &[u8]) -> bool,
    ) -> Option<usize> {
        let layout = Layout::new::<SignalFrame>();
        let aligned_sp = (sp - layout.size()) & !(layout.align() - 1);
        let frame = SignalFrame {
            ucontext: UContext::new(uctx, restore_blocked),
            siginfo: match delivery {
                Delivery::Full(sig) => sig.clone(),
                Delivery::Direct(encoded) => decode_direct(*encoded),
            },
            saved: SavedContext::capture(uctx),
        };
        let bytes = unsafe {
            slice::from_raw_parts(
                &frame as *const SignalFrame as *const u8,
                core::mem::size_of::<SignalFrame>(),
            )
        };
        if !write_user(aligned_sp, bytes) {
            return None;
        }
        uctx.set_arg1(aligned_sp + offset_of!(SignalFrame, siginfo));
        uctx.set_arg2(aligned_sp + offset_of!(SignalFrame, ucontext));
        Some(aligned_sp)
    }

    #[cold]
    #[inline(never)]
    fn handle_non_handler(&self, signo: Signo, action: &SignalAction) -> Option<SignalOSAction> {
        match action.disposition {
            SignalDisposition::Default => match signo.default_action() {
                DefaultSignalAction::Terminate => Some(SignalOSAction::Terminate),
                DefaultSignalAction::CoreDump => Some(SignalOSAction::CoreDump),
                DefaultSignalAction::Stop => Some(SignalOSAction::Stop),
                DefaultSignalAction::Ignore => None,
                DefaultSignalAction::Continue => Some(SignalOSAction::Continue),
            },
            SignalDisposition::Ignore => None,
            SignalDisposition::Handler(_) => None,
        }
    }

    fn handle_delivery(
        &self,
        uctx: &mut UserContext,
        restore_blocked: SignalSet,
        signo: Signo,
        delivery: &Delivery,
        action: &SignalAction,
        write_user: &mut impl FnMut(usize, &[u8]) -> bool,
    ) -> Option<SignalOSAction> {
        let SignalDisposition::Handler(handler) = action.disposition else {
            return self.handle_non_handler(signo, action);
        };
        let flags = action.flags;
        let sp = if flags.contains(SignalActionFlags::ONSTACK) {
            self.onstack_sp(uctx)
        } else {
            uctx.sp()
        };

        let aligned_sp = if flags.contains(SignalActionFlags::SIGINFO) {
            match self.write_siginfo_frame(uctx, restore_blocked, delivery, sp, &mut *write_user) {
                Some(sp) => sp,
                None => return Some(SignalOSAction::CoreDump),
            }
        } else {
            let layout = Layout::new::<CompactSignalFrame>();
            let aligned_sp = (sp - layout.size()) & !(layout.align() - 1);
            #[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
            {
                if !crate::arch::write_compact_frame(
                    aligned_sp,
                    uctx,
                    COMPACT_SIGNAL_FRAME_MAGIC,
                    restore_blocked,
                    &mut *write_user,
                ) {
                    return Some(SignalOSAction::CoreDump);
                }
            }
            #[cfg(not(any(target_arch = "riscv64", target_arch = "loongarch64")))]
            {
                let frame = CompactSignalFrame {
                    magic: COMPACT_SIGNAL_FRAME_MAGIC,
                    saved: SavedContext::capture(uctx),
                    sigmask: restore_blocked,
                    mcontext: CompactMContext::new(uctx),
                };
                let bytes = unsafe {
                    slice::from_raw_parts(
                        &frame as *const CompactSignalFrame as *const u8,
                        core::mem::size_of::<CompactSignalFrame>(),
                    )
                };
                if !write_user(aligned_sp, bytes) {
                    return Some(SignalOSAction::CoreDump);
                }
            }
            uctx.set_arg1(0);
            uctx.set_arg2(0);
            aligned_sp
        };

        uctx.set_ip(handler as usize);
        uctx.set_sp(aligned_sp);
        uctx.set_arg0(signo as _);

        let restorer = action
            .restorer
            .map_or(self.proc.default_restorer, |f| f as _);
        #[cfg(target_arch = "x86_64")]
        {
            let new_sp = uctx.sp() - 8;
            let bytes = unsafe {
                slice::from_raw_parts(
                    &restorer as *const usize as *const u8,
                    core::mem::size_of::<usize>(),
                )
            };
            if !write_user(new_sp, bytes) {
                return Some(SignalOSAction::CoreDump);
            }
            uctx.set_sp(new_sp);
        }
        #[cfg(not(target_arch = "x86_64"))]
        uctx.set_ra(restorer);

        let mut add_blocked = action.mask;
        if !flags.contains(SignalActionFlags::NODEFER) {
            add_blocked.add(signo);
        }

        if flags.contains(SignalActionFlags::RESETHAND) {
            self.reset_handler_on_entry(signo);
        }
        let blocked = self.blocked.load(Ordering::Relaxed);
        self.blocked
            .store(blocked | add_blocked.bits(), Ordering::Relaxed);
        Some(SignalOSAction::Handler)
    }

    #[cold]
    fn check_signals_slow(
        &self,
        uctx: &mut UserContext,
        restore_blocked: Option<SignalSet>,
        delivered: &mut impl FnMut(&mut SignalInfo) -> bool,
    ) -> Option<(SignalInfo, SignalOSAction)> {
        let blocked = SignalSet::from_bits(self.blocked.load(Ordering::Relaxed));
        let mask = !blocked;
        let restore_blocked = restore_blocked.unwrap_or(blocked);

        loop {
            let delivery = self.next_delivery(&mask, delivered)?;
            let sig = match delivery {
                Delivery::Full(sig) => sig,
                Delivery::Direct(encoded) => decode_direct(encoded),
            };
            let signo = sig.signo();
            let action = self.proc.fast_action(signo);
            if let Some(os_action) = self.handle_signal(uctx, restore_blocked, &sig, &action) {
                break Some((sig, os_action));
            }
        }
    }

    /// Checks pending signals and handle them.
    ///
    /// The callback runs after each signal is dequeued and without holding the
    /// pending-signal lock. Returning `false` drops that signal and checks the
    /// next one.
    ///
    /// Returns the signal number and the action the OS should take, if any.
    #[inline(always)]
    pub fn check_signals(
        &self,
        uctx: &mut UserContext,
        restore_blocked: Option<SignalSet>,
        mut delivered: impl FnMut(&mut SignalInfo) -> bool,
    ) -> Option<(SignalInfo, SignalOSAction)> {
        // Fast path: thread and process queue hints remain independent, and
        // the direct self-signal slot must also be observed.
        if !self.possibly_has_signal.load(Ordering::Relaxed)
            && !self.proc.possibly_has_signal.load(Ordering::Relaxed)
            && self.direct.load(Ordering::Relaxed) == 0
        {
            return None;
        }
        self.check_signals_slow(uctx, restore_blocked, &mut delivered)
    }

    /// Kernel entry that writes handler frames through a caller-provided user
    /// memory writer and returns only the delivered signal number.
    pub fn check_signals_signo(
        &self,
        uctx: &mut UserContext,
        restore_blocked: Option<SignalSet>,
        mut delivered: impl FnMut(&mut SignalInfo) -> bool,
        mut write_user: impl FnMut(usize, &[u8]) -> bool,
    ) -> Option<(Signo, SignalOSAction)> {
        if !self.possibly_has_signal.load(Ordering::Relaxed)
            && !self.proc.possibly_has_signal.load(Ordering::Relaxed)
            && self.direct.load(Ordering::Relaxed) == 0
        {
            return None;
        }

        let blocked = SignalSet::from_bits(self.blocked.load(Ordering::Relaxed));
        let mask = !blocked;
        let restore_blocked = restore_blocked.unwrap_or(blocked);

        loop {
            let delivery = self.next_delivery(&mask, &mut delivered)?;
            let signo = delivery.signo();
            let action = self.proc.fast_action(signo);
            if let Some(os_action) = self.handle_delivery(
                uctx,
                restore_blocked,
                signo,
                &delivery,
                &action,
                &mut write_user,
            ) {
                return Some((signo, os_action));
            }
        }
    }

    /// Restores the signal frame. Called by `sigreturn`.
    pub fn restore(&self, uctx: &mut UserContext) {
        let frame_ptr = uctx.sp() as *const usize;
        // FIXME: remove this `unsafe`
        if unsafe { *frame_ptr } == COMPACT_SIGNAL_FRAME_MAGIC {
            let frame = unsafe { &*(frame_ptr as *const CompactSignalFrame) };
            frame.saved.restore(uctx);
            frame.mcontext.restore(uctx);

            self.blocked.store(frame.sigmask.bits(), Ordering::Relaxed);
            return;
        }

        let frame_ptr = frame_ptr as *const SignalFrame;
        let frame = unsafe { &*frame_ptr };

        frame.saved.restore(uctx);
        frame.ucontext.mcontext.restore(uctx);

        self.blocked
            .store(frame.ucontext.sigmask.bits(), Ordering::Relaxed);
    }

    /// Enqueues a signal to the thread.
    ///
    /// Returns whether the signal was added to the pending queue and whether
    /// the task would be woken up by it (i.e. it was not blocked or ignored).
    ///
    /// See [`ProcessSignalManager::enqueue_signal`] for the process-level version.
    #[must_use]
    pub fn enqueue_signal(&self, sig: SignalInfo) -> (bool, bool) {
        let signo = sig.signo();
        if self.proc.signal_ignored(signo) {
            return (false, false);
        }

        let mut pending = self.pending.lock();
        let enqueued = pending.put_signal(sig);
        if enqueued {
            self.possibly_has_signal.store(true, Ordering::Relaxed);
        }
        (enqueued, !self.signal_blocked(signo))
    }

    /// Sends a signal to the thread.
    ///
    /// Returns `true` if the task was woken up by the signal (i.e. the signal
    /// was not blocked and not ignored).
    ///
    /// See [`ProcessSignalManager::send_signal`] for the process-level version.
    #[must_use]
    pub fn send_signal(&self, sig: SignalInfo) -> bool {
        self.enqueue_signal(sig).1
    }

    /// Remove the pending notification of a deleted or rearmed thread timer.
    pub fn cancel_timer(&self, signo: Signo, id: i32) {
        self.pending.lock().cancel_timer(signo, id);
    }

    /// Gets the blocked signals.
    pub fn blocked(&self) -> SignalSet {
        SignalSet::from_bits(self.blocked.load(Ordering::Relaxed))
    }

    /// Sets the blocked signals. Return the old value.
    pub fn set_blocked(&self, mut set: SignalSet) -> SignalSet {
        set.remove(Signo::SIGKILL);
        set.remove(Signo::SIGSTOP);
        self.possibly_has_signal.store(true, Ordering::Relaxed);
        SignalSet::from_bits(self.blocked.swap(set.bits(), Ordering::Relaxed))
    }

    /// Checks if a signal is blocked.
    pub fn signal_blocked(&self, signo: Signo) -> bool {
        SignalSet::from_bits(self.blocked.load(Ordering::Relaxed)).has(signo)
    }

    /// Gets the signal stack.
    pub fn stack(&self) -> SignalStack {
        self.stack.lock().clone()
    }

    /// Sets the signal stack.
    pub fn set_stack(&self, stack: SignalStack) {
        *self.stack.lock() = stack;
    }

    /// Gets current pending signals.
    pub fn pending(&self) -> SignalSet {
        let mut set = self.pending.lock().set | self.proc.pending();
        let direct = self.direct.load(Ordering::Relaxed);
        if direct != 0 {
            set.add(decode_direct_signo(direct));
        }
        set
    }
}

impl Drop for ThreadSignalManager {
    fn drop(&mut self) {
        self.proc.thread_count.fetch_sub(1, Ordering::AcqRel);
    }
}
