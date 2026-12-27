// Modified by Team 又是内核 (2026) from axtask 0.3.0-preview.2 (crates.io).
use alloc::collections::BTreeMap;
#[cfg(feature = "irq")]
use core::sync::atomic::{AtomicUsize, Ordering};
use core::{
    fmt,
    pin::Pin,
    task::{Context, Poll, Waker},
    time::Duration,
};

use axerrno::AxError;
use axhal::time::{TimeValue, wall_time};
use futures_util::{FutureExt, select_biased};

#[cfg(feature = "irq")]
static TIMER_REARM_HOOK: AtomicUsize = AtomicUsize::new(0);

#[cfg(feature = "irq")]
pub(crate) fn register_rearm_hook(hook: fn(u64)) {
    TIMER_REARM_HOOK.store(hook as usize, Ordering::Release);
}

#[cfg(feature = "irq")]
fn deadline_to_monotonic_ns(deadline: TimeValue) -> u64 {
    let wall_ns = u64::try_from(deadline.as_nanos()).unwrap_or(u64::MAX);
    wall_ns.saturating_sub(axhal::time::epochoffset_nanos())
}

#[cfg(feature = "irq")]
fn notify_timer_rearm(deadline: TimeValue) {
    let hook = TIMER_REARM_HOOK.load(Ordering::Acquire);
    if hook != 0 {
        // SAFETY: only `fn(u64)` function pointers are stored in this hook.
        let hook: fn(u64) = unsafe { core::mem::transmute(hook) };
        hook(deadline_to_monotonic_ns(deadline));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct TimerKey {
    deadline: TimeValue,
    key: u64,
}

struct TimerRuntime {
    key: u64,
    wheel: BTreeMap<TimerKey, Waker>,
}

impl TimerRuntime {
    const fn new() -> Self {
        TimerRuntime {
            key: 0,
            wheel: BTreeMap::new(),
        }
    }

    fn add(&mut self, deadline: TimeValue) -> Option<TimerKey> {
        if deadline <= wall_time() {
            return None;
        }

        let key = TimerKey {
            deadline,
            key: self.key,
        };
        self.wheel.insert(key, Waker::noop().clone());
        self.key += 1;
        #[cfg(feature = "irq")]
        notify_timer_rearm(deadline);

        Some(key)
    }

    fn add_waker(&mut self, deadline: TimeValue, waker: &Waker) -> Option<TimerKey> {
        if deadline <= wall_time() {
            return None;
        }
        let key = TimerKey {
            deadline,
            key: self.key,
        };
        self.wheel.insert(key, waker.clone());
        self.key += 1;
        #[cfg(feature = "irq")]
        notify_timer_rearm(deadline);
        Some(key)
    }

    fn poll(&mut self, key: &TimerKey, cx: &mut Context<'_>) -> Poll<()> {
        if let Some(w) = self.wheel.get_mut(key) {
            *w = cx.waker().clone();
            Poll::Pending
        } else {
            Poll::Ready(())
        }
    }

    fn cancel(&mut self, key: &TimerKey) {
        self.wheel.remove(key);
    }

    fn wake(&mut self, now: TimeValue) -> bool {
        let Some((first, _)) = self.wheel.first_key_value() else {
            return false;
        };
        if first.deadline > now {
            return false;
        }

        let pending = self.wheel.split_off(&TimerKey {
            deadline: now,
            key: u64::MAX,
        });

        let expired = core::mem::replace(&mut self.wheel, pending);
        let had_expired = !expired.is_empty();
        // Publish deferred state before waking so a woken waiter that polls
        // immediately observes the need to advance interface/timer state.
        if had_expired {
            super::mark_deferred_wake();
        }
        for (_, w) in expired {
            w.wake();
        }
        true
    }
}

percpu_static! {
    TIMER_RUNTIME: TimerRuntime = TimerRuntime::new(),
}

#[allow(dead_code)]
pub(crate) fn check_timer_events() -> bool {
    // SAFETY: only called with IRQs disabled in timer::check_events.
    let runtime = unsafe { TIMER_RUNTIME.current_ref_mut_raw() };
    if runtime.wheel.is_empty() {
        false
    } else {
        runtime.wake(wall_time())
    }
}

#[cfg(feature = "irq")]
pub(crate) fn next_deadline_ns() -> Option<u64> {
    // SAFETY: called with IRQs disabled from the timer IRQ handler.
    let runtime = unsafe { TIMER_RUNTIME.current_ref_raw() };
    let (key, _) = runtime.wheel.first_key_value()?;
    Some(deadline_to_monotonic_ns(key.deadline))
}

fn with_current<R>(f: impl FnOnce(&mut TimerRuntime) -> R) -> R {
    // FIXME: optimize `percpu` crate! should disable irq and provide more apis
    let _g = kernel_guard::NoPreemptIrqSave::new();
    f(unsafe { TIMER_RUNTIME.current_ref_mut_raw() })
}

#[cfg(all(
    feature = "irq",
    any(target_arch = "loongarch64", target_arch = "riscv64")
))]
pub(crate) fn poll_idle_timers() -> bool {
    // Avoid a QEMU vCPU halt/wake near a queued deadline; idle normally
    // when the next timer is farther away or there are none.
    const POLL_WINDOW: Duration = Duration::from_millis(50);
    let _g = kernel_guard::NoPreemptIrqSave::new();
    // SAFETY: the guard prevents IRQs and migration during the queue access.
    let runtime = unsafe { TIMER_RUNTIME.current_ref_mut_raw() };
    let Some((&key, _)) = runtime.wheel.first_key_value() else {
        return false;
    };
    let now = wall_time();
    if key.deadline <= now {
        runtime.wake(now);
        // Schedule ready work before restoring interrupts. No timer-queue
        // reference is used across the context switch.
        crate::current_run_queue::<kernel_guard::NoOp>().yield_current();
        return true;
    }
    key.deadline - now <= POLL_WINDOW
}

/// Future returned by `sleep` and `sleep_until`.
#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct TimerFuture(TimerKey);

impl Future for TimerFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        with_current(|r| r.poll(&self.0, cx))
    }
}

impl Drop for TimerFuture {
    fn drop(&mut self) {
        with_current(|r| r.cancel(&self.0));
    }
}

/// Waits until `duration` has elapsed.
pub async fn sleep(duration: Duration) {
    sleep_until(wall_time() + duration).await
}

/// Waits until `deadline` is reached.
pub async fn sleep_until(deadline: TimeValue) {
    let key = with_current(|r| r.add(deadline));
    if let Some(key) = key {
        TimerFuture(key).await;
    }
}

/// A registered timer waker that removes its deadline on drop.
pub struct TimerWaker {
    key: Option<TimerKey>,
}

impl TimerWaker {
    /// Returns true when the deadline was already expired at registration.
    pub fn is_expired(&self) -> bool {
        self.key.is_none()
    }
}

impl Drop for TimerWaker {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            with_current(|r| r.cancel(&key));
        }
    }
}

/// Register a waker for a timer deadline without allocating a future.
pub fn register_timer_waker(deadline: TimeValue, waker: &Waker) -> TimerWaker {
    let key = with_current(|r| r.add_waker(deadline, waker));
    TimerWaker { key }
}

/// Error returned by [`timeout`] and [`timeout_at`].
#[derive(Debug, PartialEq, Eq)]
pub struct Elapsed(());

impl fmt::Display for Elapsed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "deadline elapsed")
    }
}

impl core::error::Error for Elapsed {}

impl From<Elapsed> for AxError {
    fn from(_: Elapsed) -> Self {
        AxError::TimedOut
    }
}

/// Requires a `Future` to complete before the specified duration has elapsed.
pub async fn timeout<F: IntoFuture>(
    duration: Option<Duration>,
    f: F,
) -> Result<F::Output, Elapsed> {
    timeout_at(
        duration.and_then(|x| x.checked_add(axhal::time::wall_time())),
        f,
    )
    .await
}

/// Requires a `Future` to complete before the specified deadline.
pub async fn timeout_at<F: IntoFuture>(
    deadline: Option<TimeValue>,
    f: F,
) -> Result<F::Output, Elapsed> {
    if let Some(deadline) = deadline {
        select_biased! {
            res = f.into_future().fuse() => Ok(res),
            _ = sleep_until(deadline).fuse() => Err(Elapsed(())),
        }
    } else {
        Ok(f.await)
    }
}
