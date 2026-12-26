// Modified by Team 又是内核 (2026) from axtask 0.3.0-preview.2 (crates.io).
use core::{future::poll_fn, task::Poll};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, PollGuard, Pollable};

/// A helper to wrap a synchronous non-blocking I/O function into an
/// asynchronous function.
///
/// # Arguments
///
/// * `pollable`: The pollable object to register for I/O events.
/// * `events`: The I/O events to wait for.
/// * `non_blocking`: If true, the function will return `AxError::WouldBlock`
///   immediately when the I/O operation would block.
/// * `f`: The synchronous non-blocking I/O function to be wrapped. It should
///   return `AxError::WouldBlock` when the operation would block.
pub async fn poll_io<P: Pollable, F: FnMut() -> AxResult<T>, T>(
    pollable: &P,
    events: IoEvents,
    non_blocking: bool,
    mut f: F,
) -> AxResult<T> {
    let mut registration = PollGuard::new(pollable, events);
    super::interruptible(poll_fn(move |cx| {
        super::process_deferred_wake();
        match f() {
            Ok(value) => Poll::Ready(Ok(value)),
            Err(AxError::WouldBlock) => {
                if non_blocking {
                    return Poll::Ready(Err(AxError::WouldBlock));
                }
                registration.arm(cx.waker());
                pollable.register(cx, events);
                for _ in 0..4 {
                    if !super::process_deferred_wake() {
                        break;
                    }
                    match f() {
                        Ok(value) => return Poll::Ready(Ok(value)),
                        Err(AxError::WouldBlock) => {}
                        Err(e) => return Poll::Ready(Err(e)),
                    }
                    registration.arm(cx.waker());
                    pollable.register(cx, events);
                }
                if super::has_deferred_wake() {
                    // Do not sleep while deferred state still needs advancing;
                    // the next poll will process it before trying to block.
                    cx.waker().wake_by_ref();
                }
                match f() {
                    Ok(value) => Poll::Ready(Ok(value)),
                    Err(AxError::WouldBlock) => Poll::Pending,
                    Err(e) => Poll::Ready(Err(e)),
                }
            }
            Err(e) => Poll::Ready(Err(e)),
        }
    }))
    .await?
}

#[cfg(feature = "irq")]
use alloc::{
    collections::{BTreeMap, btree_map::Entry},
    sync::Arc,
};
#[cfg(feature = "irq")]
use axpoll::PollSet;
#[cfg(feature = "irq")]
use kspin::SpinNoIrq;

#[cfg(feature = "irq")]
static POLL_IRQ: SpinNoIrq<BTreeMap<usize, Arc<PollSet>>> = SpinNoIrq::new(BTreeMap::new());

#[cfg(feature = "irq")]
fn irq_hook(irq: usize) {
    super::mark_deferred_wake();
    // Clone the Arc under the lock, then wake outside it. The PollSet itself
    // is IRQ-safe and its wake path performs no heap allocation/free.
    let poll_set = POLL_IRQ.lock().get(&irq).map(Arc::clone);
    if let Some(poll_set) = poll_set {
        poll_set.wake();
    }
}

#[cfg(feature = "irq")]
/// Registers a waker for the given IRQ number.
pub fn register_irq_waker(irq: usize, waker: &core::task::Waker) {
    let newly_registered = {
        let mut map = POLL_IRQ.lock();
        match map.entry(irq) {
            Entry::Vacant(e) => {
                let poll_set = e.insert(Arc::new(PollSet::new()));
                poll_set.register(waker);
                true
            }
            Entry::Occupied(e) => {
                e.get().register(waker);
                false
            }
        }
    };
    if newly_registered {
        // Install both the hook and the waiter before enabling the line so an
        // early interrupt cannot observe a half-initialized map.
        axhal::irq::register_irq_hook(irq_hook);
        axhal::irq::set_enable(irq, true);
    }
}

/// Removes a waker registered for the given IRQ line.
#[cfg(feature = "irq")]
pub fn unregister_irq_waker(irq: usize, waker: &core::task::Waker) {
    let poll_set = POLL_IRQ.lock().get(&irq).map(Arc::clone);
    if let Some(poll_set) = poll_set {
        poll_set.unregister(waker);
    }
}
