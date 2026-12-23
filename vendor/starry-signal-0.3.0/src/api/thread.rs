use alloc::sync::Arc;
use core::{
    alloc::Layout,
    mem::offset_of,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

use axcpu::uspace::UserContext;
use kspin::SpinNoIrq;
use starry_vm::VmMutPtr;

use super::ProcessSignalManager;
use crate::{
    DefaultSignalAction, PendingSignals, SignalAction, SignalActionFlags, SignalDisposition,
    SignalInfo, SignalOSAction, SignalSet, SignalStack, Signo, arch::{SavedContext, UContext},
};

struct SignalFrame {
    ucontext: UContext,
    siginfo: SignalInfo,
    saved: SavedContext,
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

    possibly_has_signal: AtomicBool,
}

impl ThreadSignalManager {
    pub fn new(tid: u32, proc: Arc<ProcessSignalManager>) -> Arc<Self> {
        let this = Arc::new(Self {
            proc: proc.clone(),

            pending: SpinNoIrq::new(PendingSignals::default()),
            blocked: AtomicU64::new(0),
            stack: SpinNoIrq::new(SignalStack::default()),

            possibly_has_signal: AtomicBool::new(false),
        });
        proc.children.lock().push((tid, Arc::downgrade(&this)));
        proc.thread_count.fetch_add(1, Ordering::AcqRel);
        this
    }

    /// Dequeues a signal from the thread's pending signals.
    #[must_use]
    pub fn dequeue_signal(&self, mask: &SignalSet) -> Option<SignalInfo> {
        self.pending
            .lock()
            .dequeue_signal(mask)
            .or_else(|| self.proc.dequeue_signal(mask))
    }

    pub fn process(&self) -> &Arc<ProcessSignalManager> {
        &self.proc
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
                    self.proc.actions.lock()[signo] = SignalAction::default();
                }
                self.blocked
                    .fetch_or(add_blocked.bits(), Ordering::AcqRel);
                Some(SignalOSAction::Handler)
            }
        }
    }

    #[cold]
    fn check_signals_slow(
        &self,
        uctx: &mut UserContext,
        restore_blocked: Option<SignalSet>,
        delivered: &mut impl FnMut(&mut SignalInfo) -> bool,
    ) -> Option<(SignalInfo, SignalOSAction)> {
        let blocked = SignalSet::from_bits(self.blocked.load(Ordering::Acquire));
        let mask = !blocked;
        let restore_blocked = restore_blocked.unwrap_or(blocked);

        loop {
            let sig = if self.possibly_has_signal.load(Ordering::Acquire) {
                let mut pending = self.pending.lock();
                let sig = pending.dequeue_signal(&mask);
                if sig.is_none() {
                    // Do not clear the hint after a concurrent enqueue.
                    self.possibly_has_signal.store(false, Ordering::Release);
                }
                sig
            } else {
                None
            };
            let mut sig = sig.or_else(|| self.proc.dequeue_signal(&mask))?;
            if !delivered(&mut sig) {
                continue;
            }

            let action = self.proc.actions.lock()[sig.signo()].clone();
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
    pub fn check_signals(
        &self,
        uctx: &mut UserContext,
        restore_blocked: Option<SignalSet>,
        mut delivered: impl FnMut(&mut SignalInfo) -> bool,
    ) -> Option<(SignalInfo, SignalOSAction)> {
        // Fast path
        if !self.possibly_has_signal.load(Ordering::Acquire)
            && !self.proc.possibly_has_signal.load(Ordering::Acquire)
        {
            return None;
        }
        self.check_signals_slow(uctx, restore_blocked, &mut delivered)
    }

    /// Restores the signal frame. Called by `sigreturn`.
    pub fn restore(&self, uctx: &mut UserContext) {
        let frame_ptr = uctx.sp() as *const SignalFrame;
        // FIXME: remove this `unsafe`
        let frame = unsafe { &*frame_ptr };

        frame.saved.restore(uctx);
        frame.ucontext.mcontext.restore(uctx);

        self.blocked
            .store(frame.ucontext.sigmask.bits(), Ordering::Release);
        self.possibly_has_signal.store(true, Ordering::Release);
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

        let enqueued = self.pending.lock().put_signal(sig);
        if enqueued {
            self.possibly_has_signal.store(true, Ordering::Release);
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
        SignalSet::from_bits(self.blocked.load(Ordering::Acquire))
    }

    /// Sets the blocked signals. Return the old value.
    pub fn set_blocked(&self, mut set: SignalSet) -> SignalSet {
        set.remove(Signo::SIGKILL);
        set.remove(Signo::SIGSTOP);
        self.possibly_has_signal.store(true, Ordering::Release);
        SignalSet::from_bits(self.blocked.swap(set.bits(), Ordering::AcqRel))
    }

    /// Checks if a signal is blocked.
    pub fn signal_blocked(&self, signo: Signo) -> bool {
        SignalSet::from_bits(self.blocked.load(Ordering::Acquire)).has(signo)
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
        self.pending.lock().set | self.proc.pending()
    }
}

impl Drop for ThreadSignalManager {
    fn drop(&mut self) {
        self.proc.thread_count.fetch_sub(1, Ordering::AcqRel);
    }
}
