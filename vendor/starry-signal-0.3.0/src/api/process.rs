// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use alloc::{
    boxed::Box,
    sync::{Arc, Weak},
    vec,
    vec::Vec,
};
use core::{
    array,
    ops::{Index, IndexMut},
    sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering},
};

use kspin::SpinNoIrq;
use linux_raw_sys::general::kernel_sigaction;

use crate::{
    DefaultSignalAction, PendingSignals, SignalAction, SignalActionFlags, SignalDisposition,
    SignalInfo, SignalSet, Signo, api::ThreadSignalManager,
};

struct FastSnapshot {
    action: SignalAction,
    kaction: kernel_sigaction,
}

impl FastSnapshot {
    fn new(action: &SignalAction) -> Self {
        Self {
            action: action.clone(),
            kaction: action.into(),
        }
    }

    fn default_snapshot() -> Self {
        Self::new(&SignalAction::default())
    }
}

const INVALID_ACTION_PTR: usize = usize::MAX;

#[inline(always)]
fn invalid_action_ptr() -> *mut FastSnapshot {
    core::ptr::without_provenance_mut(INVALID_ACTION_PTR)
}

#[inline(always)]
fn action_ptr_invalid(ptr: *mut FastSnapshot) -> bool {
    ptr as usize == INVALID_ACTION_PTR
}

struct FastAction {
    current: AtomicPtr<FastSnapshot>,
}

impl FastAction {
    fn default_entry() -> Self {
        Self {
            current: AtomicPtr::new(core::ptr::null_mut()),
        }
    }

    fn store(
        &self,
        action: &SignalAction,
        keepers: &SpinNoIrq<Vec<Box<FastSnapshot>>>,
        default: &FastSnapshot,
    ) {
        let ptr = if action.same(&default.action) {
            core::ptr::null_mut()
        } else {
            let snapshot = Box::new(FastSnapshot::new(action));
            let ptr = (&*snapshot) as *const FastSnapshot as *mut FastSnapshot;
            keepers.lock().push(snapshot);
            ptr
        };
        self.current.store(ptr, Ordering::Release);
    }

    fn action(&self, default: &FastSnapshot) -> Option<SignalAction> {
        let ptr = self.current.load(Ordering::Acquire);
        if action_ptr_invalid(ptr) {
            None
        } else if ptr.is_null() {
            Some(default.action)
        } else {
            // SAFETY: `keepers` retains every published snapshot until drop.
            Some(unsafe { (*ptr).action })
        }
    }

    fn kaction(&self, default: &FastSnapshot) -> Option<kernel_sigaction> {
        let ptr = self.current.load(Ordering::Acquire);
        if action_ptr_invalid(ptr) {
            None
        } else if ptr.is_null() {
            Some(default.kaction)
        } else {
            // SAFETY: `keepers` retains every published snapshot until drop.
            Some(unsafe { (*ptr).kaction })
        }
    }

    fn kaction_ptr(&self, default: &FastSnapshot) -> Option<*const kernel_sigaction> {
        let ptr = self.current.load(Ordering::Acquire);
        if action_ptr_invalid(ptr) {
            None
        } else if ptr.is_null() {
            Some(core::ptr::addr_of!(default.kaction))
        } else {
            // SAFETY: `keepers` retains every published snapshot until drop.
            Some(unsafe { core::ptr::addr_of!((*ptr).kaction) })
        }
    }

    fn kind(&self) -> Option<usize> {
        let ptr = self.current.load(Ordering::Acquire);
        if action_ptr_invalid(ptr) {
            None
        } else if ptr.is_null() {
            Some(0)
        } else {
            // SAFETY: `keepers` retains every published snapshot until drop.
            let action = unsafe { &(*ptr).action };
            Some(match &action.disposition {
                SignalDisposition::Default => 0,
                SignalDisposition::Ignore => 1,
                SignalDisposition::Handler(handler) => *handler as usize,
            })
        }
    }
}

pub(crate) struct FastActions {
    entries: [FastAction; 64],
    default: FastSnapshot,
    keepers: SpinNoIrq<Vec<Box<FastSnapshot>>>,
}

impl FastActions {
    fn from_actions(actions: &[SignalAction; 64]) -> Self {
        let this = Self {
            entries: array::from_fn(|_| FastAction::default_entry()),
            default: FastSnapshot::default_snapshot(),
            keepers: SpinNoIrq::new(Vec::new()),
        };
        for (i, action) in actions.iter().enumerate() {
            this.entries[i].store(action, &this.keepers, &this.default);
        }
        this
    }

    fn all_default() -> Self {
        Self {
            entries: array::from_fn(|_| FastAction::default_entry()),
            default: FastSnapshot::default_snapshot(),
            keepers: SpinNoIrq::new(Vec::new()),
        }
    }

    fn store(&self, signo: Signo, action: &SignalAction) {
        self.entries[signo as usize - 1].store(action, &self.keepers, &self.default);
    }

    fn load(&self, signo: Signo) -> Option<SignalAction> {
        self.entries[signo as usize - 1].action(&self.default)
    }

    fn kaction(&self, signo: Signo) -> Option<kernel_sigaction> {
        self.entries[signo as usize - 1].kaction(&self.default)
    }

    fn kaction_ptr(&self, signo: Signo) -> Option<*const kernel_sigaction> {
        self.entries[signo as usize - 1].kaction_ptr(&self.default)
    }

    fn kind(&self, signo: Signo) -> Option<usize> {
        self.entries[signo as usize - 1].kind()
    }

    fn invalidate(&self) {
        for entry in &self.entries {
            entry.current.store(invalid_action_ptr(), Ordering::Release);
        }
    }
}

/// Signal actions for a process.
pub struct SignalActions {
    actions: [SignalAction; 64],
    fast: Arc<FastActions>,
}

impl Default for SignalActions {
    fn default() -> Self {
        Self {
            actions: array::from_fn(|_| SignalAction::default()),
            fast: Arc::new(FastActions::all_default()),
        }
    }
}

impl Clone for SignalActions {
    fn clone(&self) -> Self {
        let actions = self.actions.clone();
        let fast = Arc::new(FastActions::from_actions(&actions));
        Self { actions, fast }
    }
}

impl Drop for SignalActions {
    fn drop(&mut self) {
        self.fast.invalidate();
    }
}

impl SignalActions {
    fn fast(&self) -> Arc<FastActions> {
        self.fast.clone()
    }

    /// Installs an action, updating both the authoritative table and its
    /// lock-free snapshot.
    pub fn set_action(&mut self, signo: Signo, action: SignalAction) {
        self.fast.store(signo, &action);
        self.actions[signo as usize - 1] = action;
    }
}

impl Index<Signo> for SignalActions {
    type Output = SignalAction;

    fn index(&self, signo: Signo) -> &SignalAction {
        &self.actions[signo as usize - 1]
    }
}

impl IndexMut<Signo> for SignalActions {
    fn index_mut(&mut self, signo: Signo) -> &mut SignalAction {
        &mut self.actions[signo as usize - 1]
    }
}

/// Process-level signal manager.
pub struct ProcessSignalManager {
    /// The process-level shared pending signals
    pending: SpinNoIrq<PendingSignals>,

    /// The signal actions
    pub actions: Arc<SpinNoIrq<SignalActions>>,

    fast: AtomicPtr<FastActions>,
    fast_keepers: SpinNoIrq<Vec<Arc<FastActions>>>,

    /// The default restorer function.
    pub(crate) default_restorer: usize,

    /// Thread-level signal managers.
    pub(crate) children: SpinNoIrq<Vec<(u32, Weak<ThreadSignalManager>)>>,

    /// Number of live thread signal managers.
    pub(crate) thread_count: AtomicUsize,

    pub(crate) possibly_has_signal: AtomicBool,
}

#[inline(always)]
fn is_ignored_kind(signo: Signo, kind: usize) -> bool {
    match kind {
        1 => true,
        0 => matches!(signo.default_action(), DefaultSignalAction::Ignore),
        _ => false,
    }
}

impl ProcessSignalManager {
    /// Creates a new process signal manager.
    pub fn new(actions: Arc<SpinNoIrq<SignalActions>>, default_restorer: usize) -> Self {
        let fast = {
            let guard = actions.lock();
            let fast = guard.fast();
            let ptr = Arc::as_ptr(&fast) as *mut FastActions;
            (AtomicPtr::new(ptr), SpinNoIrq::new(vec![fast]))
        };
        Self {
            pending: SpinNoIrq::new(PendingSignals::default()),
            actions,
            fast: fast.0,
            fast_keepers: fast.1,
            default_restorer,
            children: SpinNoIrq::new(Vec::new()),
            thread_count: AtomicUsize::new(0),
            possibly_has_signal: AtomicBool::new(false),
        }
    }

    #[cold]
    #[inline(never)]
    fn refresh_fast(&self) {
        let (ptr, fast) = {
            let guard = self.actions.lock();
            let fast = guard.fast();
            let ptr = Arc::as_ptr(&fast) as *mut FastActions;
            (ptr, fast)
        };
        self.fast_keepers.lock().push(fast);
        self.fast.store(ptr, Ordering::Release);
    }

    /// Returns whether the signal is effectively ignored, using the lock-free
    /// action snapshot when possible.
    #[inline]
    pub fn fast_ignored(&self, signo: Signo) -> bool {
        let ptr = self.fast.load(Ordering::Acquire);
        // SAFETY: keepers owns every published FastActions until self drops.
        let fast = unsafe { &*ptr };
        if let Some(kind) = fast.kind(signo) {
            return is_ignored_kind(signo, kind);
        }
        self.fast_ignored_slow(signo)
    }

    #[cold]
    #[inline(never)]
    fn fast_ignored_slow(&self, signo: Signo) -> bool {
        for _ in 0..2 {
            self.refresh_fast();
            let ptr = self.fast.load(Ordering::Acquire);
            // SAFETY: keepers owns every published FastActions until self drops.
            let fast = unsafe { &*ptr };
            if let Some(kind) = fast.kind(signo) {
                return is_ignored_kind(signo, kind);
            }
        }
        match &self.actions.lock()[signo].disposition {
            SignalDisposition::Ignore => true,
            SignalDisposition::Default => {
                matches!(signo.default_action(), DefaultSignalAction::Ignore)
            }
            _ => false,
        }
    }

    /// Returns the current action without taking the action-table lock.
    #[inline]
    pub fn fast_action(&self, signo: Signo) -> SignalAction {
        let ptr = self.fast.load(Ordering::Acquire);
        // SAFETY: keepers owns every published FastActions until self drops.
        let fast = unsafe { &*ptr };
        if let Some(action) = fast.load(signo) {
            return action;
        }
        self.fast_action_slow(signo)
    }

    #[cold]
    #[inline(never)]
    fn fast_action_slow(&self, signo: Signo) -> SignalAction {
        for _ in 0..2 {
            self.refresh_fast();
            let ptr = self.fast.load(Ordering::Acquire);
            // SAFETY: keepers owns every published FastActions until self drops.
            let fast = unsafe { &*ptr };
            if let Some(action) = fast.load(signo) {
                return action;
            }
        }
        self.actions.lock()[signo].clone()
    }

    /// Returns the current action in kernel ABI form without taking the
    /// action-table lock.
    #[inline]
    pub fn fast_kernel_action(&self, signo: Signo) -> kernel_sigaction {
        let ptr = self.fast.load(Ordering::Acquire);
        // SAFETY: keepers owns every published FastActions until self drops.
        let fast = unsafe { &*ptr };
        if let Some(action) = fast.kaction(signo) {
            return action;
        }
        self.fast_kernel_action_slow(signo)
    }

    #[cold]
    #[inline(never)]
    fn fast_kernel_action_slow(&self, signo: Signo) -> kernel_sigaction {
        for _ in 0..2 {
            self.refresh_fast();
            let ptr = self.fast.load(Ordering::Acquire);
            // SAFETY: keepers owns every published FastActions until self drops.
            let fast = unsafe { &*ptr };
            if let Some(action) = fast.kaction(signo) {
                return action;
            }
        }
        (&self.actions.lock()[signo]).into()
    }

    /// Returns a pointer to the current kernel-ABI action snapshot. The
    /// returned storage stays valid while this manager is alive.
    #[inline]
    pub fn fast_kernel_action_ptr(&self, signo: Signo) -> Option<*const kernel_sigaction> {
        let ptr = self.fast.load(Ordering::Acquire);
        // SAFETY: keepers owns every published FastActions until self drops.
        let fast = unsafe { &*ptr };
        if let Some(action) = fast.kaction_ptr(signo) {
            return Some(action);
        }
        self.fast_kernel_action_ptr_slow(signo)
    }

    #[cold]
    #[inline(never)]
    fn fast_kernel_action_ptr_slow(&self, signo: Signo) -> Option<*const kernel_sigaction> {
        for _ in 0..2 {
            self.refresh_fast();
            let ptr = self.fast.load(Ordering::Acquire);
            // SAFETY: keepers owns every published FastActions until self drops.
            let fast = unsafe { &*ptr };
            if let Some(action) = fast.kaction_ptr(signo) {
                return Some(action);
            }
        }
        None
    }

    pub(crate) fn dequeue_signal(&self, mask: &SignalSet) -> Option<SignalInfo> {
        let mut guard = self.pending.lock();
        let result = guard.dequeue_signal(mask);
        if guard.set.is_empty() {
            self.possibly_has_signal.store(false, Ordering::Relaxed);
        }
        result
    }

    pub(crate) fn put_pending(&self, sig: SignalInfo) -> bool {
        let mut pending = self.pending.lock();
        let added = pending.put_signal(sig);
        if added {
            self.possibly_has_signal.store(true, Ordering::Relaxed);
        }
        added
    }

    /// Returns whether the pending set may contain a signal.
    pub fn may_have_pending(&self) -> bool {
        self.possibly_has_signal.load(Ordering::Relaxed)
    }

    /// Checks if a signal is ignored by the process.
    pub fn signal_ignored(&self, signo: Signo) -> bool {
        match &self.actions.lock()[signo].disposition {
            SignalDisposition::Ignore => true,
            SignalDisposition::Default => {
                matches!(signo.default_action(), DefaultSignalAction::Ignore)
            }
            _ => false,
        }
    }

    /// Checks if syscalls interrupted by the given signal can be restarted.
    pub fn can_restart(&self, signo: Signo) -> bool {
        self.actions.lock()[signo]
            .flags
            .contains(SignalActionFlags::RESTART)
    }

    fn enqueue_pending(&self, sig: SignalInfo) -> Option<bool> {
        let signo = sig.signo();
        if self.signal_ignored(signo) {
            return None;
        }

        let mut pending = self.pending.lock();
        let enqueued = pending.put_signal(sig);
        if enqueued {
            self.possibly_has_signal.store(true, Ordering::Relaxed);
        }
        Some(enqueued)
    }

    /// Enqueues a signal to the process without looking for a thread to wake.
    ///
    /// Returns `None` when the signal is ignored, or `Some(enqueued)` matching
    /// the pending-queue insertion result. The caller remains responsible for
    /// issuing any wakeup required for an unblocked target.
    #[must_use]
    pub fn enqueue_signal_nowake(&self, sig: SignalInfo) -> Option<bool> {
        self.enqueue_pending(sig)
    }

    /// Gets the number of live threads in the process.
    pub fn thread_count(&self) -> usize {
        self.thread_count.load(Ordering::Acquire)
    }

    /// Enqueues a signal to the process.
    ///
    /// Returns whether the signal was added to the pending queue and, if the
    /// signal wakes up a thread, that thread's ID.
    ///
    /// See [`ThreadSignalManager::enqueue_signal`] for the thread-level version.
    #[must_use]
    pub fn enqueue_signal(&self, sig: SignalInfo) -> (bool, Option<u32>) {
        let signo = sig.signo();
        let Some(enqueued) = self.enqueue_pending(sig) else {
            return (false, None);
        };
        let mut result = None;
        self.children.lock().retain(|(tid, thread)| {
            if let Some(thread) = thread.upgrade() {
                if result.is_none() && !thread.signal_blocked(signo) {
                    result = Some(*tid);
                }
                true
            } else {
                false
            }
        });
        (enqueued, result)
    }

    /// Sends a signal to the process.
    ///
    /// Returns `Some(tid)` if the signal wakes up a thread.
    ///
    /// See [`ThreadSignalManager::send_signal`] for the thread-level version.
    #[must_use]
    pub fn send_signal(&self, sig: SignalInfo) -> Option<u32> {
        self.enqueue_signal(sig).1
    }

    /// Remove the pending notification of a deleted or rearmed process timer.
    pub fn cancel_timer(&self, signo: Signo, id: i32) {
        self.pending.lock().cancel_timer(signo, id);
    }

    /// Gets currently pending signals.
    pub fn pending(&self) -> SignalSet {
        self.pending.lock().set
    }
}
