// Modified by Team 又是内核 (2026) from axsync 0.3.0-preview.2 (crates.io).
//! A blocking mutex implementation.

use core::sync::atomic::{AtomicUsize, Ordering};

use axtask::future::block_on;
use event_listener::{Event, listener};

/// A [`lock_api::RawMutex`] implementation.
///
/// When the mutex is locked, the current task will block and be put into the
/// wait queue. Unlocking notifies one waiter if there are any.
pub struct RawMutex {
    event: Event,
    /// Bit 0 is the locked flag; the remaining bits count registered waiters.
    state: AtomicUsize,
}

const LOCKED: usize = 1;
const WAITER: usize = 2;

impl RawMutex {
    /// Creates a [`RawMutex`].
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            event: Event::new(),
            state: AtomicUsize::new(0),
        }
    }

    #[inline(never)]
    fn lock_slow(&self) {
        let mut spin = Spin(0);

        loop {
            let state = self.state.load(Ordering::Relaxed);
            if state & LOCKED == 0 {
                if self
                    .state
                    .compare_exchange_weak(
                        state,
                        state | LOCKED,
                        Ordering::Acquire,
                        Ordering::Relaxed,
                    )
                    .is_ok()
                {
                    return;
                }
                continue;
            }

            if spin.spin() {
                continue;
            }

            // Publish the listener before incrementing the waiter count. The
            // single atomic modification order of `state` serializes waiter
            // registration with both fast and slow unlocks, so a waiter
            // either sees the released lock or is counted before unlock
            // decides whether to notify.
            {
                listener!(self.event => listener);
                let prev = self.state.fetch_add(WAITER, Ordering::SeqCst);
                if prev & LOCKED != 0 {
                    block_on(listener);
                }
                self.state.fetch_sub(WAITER, Ordering::SeqCst);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn notify_waiter(&self) {
        self.event.notify(1);
    }
}

impl Default for RawMutex {
    fn default() -> Self {
        Self::new()
    }
}

struct Spin(u32);

impl Spin {
    #[inline]
    fn spin(&mut self) -> bool {
        if self.0 >= 4 {
            return false;
        }
        self.0 += 1;
        // A short bounded spin handles tiny handoff races. Do not yield here:
        // on a uniprocessor the holder may already be runnable, and yielding
        // leaves the waiter queued behind the holder for a full scheduling
        // quantum before it ever registers on the event. Block instead.
        for _ in 0..(1 << self.0) {
            core::hint::spin_loop();
        }
        true
    }
}

unsafe impl lock_api::RawMutex for RawMutex {
    type GuardMarker = lock_api::GuardSend;

    /// Initial value for an unlocked mutex.
    ///
    /// A “non-constant” const item is a legacy way to supply an initialized
    /// value to downstream static items. Can hopefully be replaced with
    /// `const fn new() -> Self` at some point.
    #[allow(clippy::declare_interior_mutable_const)]
    const INIT: Self = RawMutex::new();

    #[inline(always)]
    fn lock(&self) {
        // One AMO handles the uncontended path without an LR/SC loop. OR-ing
        // an already-set lock bit leaves the waiter count unchanged.
        let prev = self.state.fetch_or(LOCKED, Ordering::Acquire);
        if prev & LOCKED != 0 {
            self.lock_slow();
        }
    }

    #[inline(always)]
    fn try_lock(&self) -> bool {
        self.state.fetch_or(LOCKED, Ordering::Acquire) & LOCKED == 0
    }

    #[inline(always)]
    unsafe fn unlock(&self) {
        let prev = self.state.fetch_and(!LOCKED, Ordering::SeqCst);
        debug_assert!(prev & LOCKED != 0, "released an unlocked mutex");
        if prev & !LOCKED != 0 {
            self.notify_waiter();
        }
    }

    #[inline(always)]
    fn is_locked(&self) -> bool {
        self.state.load(Ordering::Relaxed) & LOCKED != 0
    }
}

/// An alias of [`lock_api::Mutex`].
pub type Mutex<T> = lock_api::Mutex<RawMutex, T>;
/// An alias of [`lock_api::MutexGuard`].
pub type MutexGuard<'a, T> = lock_api::MutexGuard<'a, RawMutex, T>;

#[cfg(test)]
mod tests {
    use std::sync::Once;

    use axtask as thread;

    use crate::Mutex;

    static INIT: Once = Once::new();

    fn may_interrupt() {
        // simulate interrupts
        if fastrand::u8(0..3) == 0 {
            thread::yield_now();
        }
    }

    #[test]
    fn lots_and_lots() {
        INIT.call_once(thread::init_scheduler);

        const NUM_TASKS: u32 = 10;
        const NUM_ITERS: u32 = 10_000;
        static M: Mutex<u32> = Mutex::new(0);

        fn inc(delta: u32) {
            for _ in 0..NUM_ITERS {
                let mut val = M.lock();
                *val += delta;
                may_interrupt();
                drop(val);
                may_interrupt();
            }
        }

        for _ in 0..NUM_TASKS {
            thread::spawn(|| inc(1));
            thread::spawn(|| inc(2));
        }

        println!("spawn OK");
        loop {
            let val = M.lock();
            if *val == NUM_ITERS * NUM_TASKS * 3 {
                break;
            }
            may_interrupt();
            drop(val);
            may_interrupt();
        }

        assert_eq!(*M.lock(), NUM_ITERS * NUM_TASKS * 3);
        println!("Mutex test OK");
    }
}
