// Modified by Team 又是内核 (2026) from axtask 0.3.0-preview.2 (crates.io).
//! Future support.

use alloc::{sync::Arc, task::Wake};
use core::{
    fmt,
    future::poll_fn,
    pin::pin,
    task::{Context, Poll, Waker},
};

use axerrno::AxError;
use kernel_guard::NoPreemptIrqSave;
use kspin::SpinNoIrq;

use crate::{AxTaskRef, WeakAxTaskRef, current, current_run_queue, select_run_queue};

mod poll;
pub use poll::*;

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};

static DEFERRED_WAKE: AtomicBool = AtomicBool::new(false);
static DEFERRED_WAKE_HANDLER: AtomicUsize = AtomicUsize::new(0);
static DEFER_WAKE_PREEMPT: AtomicUsize = AtomicUsize::new(0);

/// Mark that a deferred wakeup needs its owner to advance kernel I/O state.
pub fn mark_deferred_wake() {
    DEFERRED_WAKE.store(true, AtomicOrdering::Release);
}

/// Whether a deferred wakeup is currently pending without consuming it.
pub fn has_deferred_wake() -> bool {
    DEFERRED_WAKE.load(AtomicOrdering::Acquire)
}

/// Consume a pending wakeup that may require advancing kernel I/O state.
pub fn take_deferred_wake() -> bool {
    DEFERRED_WAKE.swap(false, AtomicOrdering::AcqRel)
}

/// Install the handler used by generic poll loops to advance deferred state.
pub fn set_deferred_wake_handler(handler: fn()) {
    DEFERRED_WAKE_HANDLER.store(handler as usize, AtomicOrdering::Release);
}

/// Consume a pending deferred wake and invoke the registered state-advance
/// handler, if any. Returns whether a pending wake was consumed.
pub fn process_deferred_wake() -> bool {
    if !take_deferred_wake() {
        return false;
    }
    let hook = DEFERRED_WAKE_HANDLER.load(AtomicOrdering::Acquire);
    if hook != 0 {
        // SAFETY: only `fn()` function pointers are stored in this hook.
        let hook: fn() = unsafe { core::mem::transmute(hook) };
        hook();
    }
    true
}

mod time;
pub use time::*;

struct AxWaker {
    task: WeakAxTaskRef,
    woke: SpinNoIrq<bool>,
}

impl AxWaker {
    fn new(task: &AxTaskRef) -> Arc<Self> {
        Arc::new(AxWaker {
            task: Arc::downgrade(task),
            woke: SpinNoIrq::new(false),
        })
    }
}

impl Wake for AxWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if let Some(task) = self.task.upgrade() {
            let mut rq = select_run_queue::<NoPreemptIrqSave>(&task);
            *self.woke.lock() = true;
            // Wakeups normally preempt the running task instead of waiting for
            // its round-robin quantum to expire. Batching paths can defer that
            // preemption while the woken task still becomes runnable.
            #[cfg(feature = "preempt")]
            let resched = DEFER_WAKE_PREEMPT.load(AtomicOrdering::Acquire) == 0;
            #[cfg(not(feature = "preempt"))]
            let resched = true;
            rq.unblock_task(task, resched);
        }
    }
}

/// Temporarily suppresses wakeup-driven preemption. The woken task still
/// becomes runnable and is scheduled when the current task yields, blocks, or
/// exhausts its time slice.
pub struct DeferWakePreemption(());

impl Drop for DeferWakePreemption {
    fn drop(&mut self) {
        DEFER_WAKE_PREEMPT.fetch_sub(1, AtomicOrdering::AcqRel);
    }
}

pub fn defer_wake_preemption() -> DeferWakePreemption {
    DEFER_WAKE_PREEMPT.fetch_add(1, AtomicOrdering::AcqRel);
    DeferWakePreemption(())
}

/// Blocks the current task until the given future is resolved.
///
/// Note that this doesn't handle interruption and is not recommended for direct
/// use in most cases.
pub fn block_on<F: IntoFuture>(f: F) -> F::Output {
    let mut fut = pin!(f.into_future());

    let curr = current();
    // It's necessary to keep a strong reference to the current task
    // to prevent it from being dropped while blocking.
    let task = curr.clone();

    let waker = AxWaker::new(&task);
    let woke = &waker.woke;
    let waker = Waker::from(waker.clone());
    let mut cx = Context::from_waker(&waker);

    loop {
        *woke.lock() = false;
        match fut.as_mut().poll(&mut cx) {
            Poll::Pending => {
                let mut rq = current_run_queue::<NoPreemptIrqSave>();
                let woke = woke.lock();
                if !*woke {
                    rq.blocked_resched(woke);
                } else {
                    // Immediately woken
                    drop(woke);
                    crate::yield_now();
                }
            }
            Poll::Ready(output) => break output,
        }
    }
}

/// Error returned by [`interruptible`].
#[derive(Debug, PartialEq, Eq)]
pub struct Interrupted;

impl fmt::Display for Interrupted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "interrupted")
    }
}

impl core::error::Error for Interrupted {}

impl From<Interrupted> for AxError {
    fn from(_: Interrupted) -> Self {
        AxError::Interrupted
    }
}

/// Makes a future interruptible.
pub async fn interruptible<F: IntoFuture>(f: F) -> Result<F::Output, Interrupted> {
    let mut f = pin!(f.into_future());
    let curr = current();
    poll_fn(|cx| {
        if curr.poll_interrupt(cx).is_ready() {
            return Poll::Ready(Err(Interrupted));
        }
        f.as_mut().poll(cx).map(Ok)
    })
    .await
}
