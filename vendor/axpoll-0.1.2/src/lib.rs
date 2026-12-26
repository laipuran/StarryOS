// Modified by Team 又是内核 (2026) from axpoll 0.1.2 (crates.io).
//! A library for polling I/O events and waking up tasks.

#![no_std]
#![deny(missing_docs)]

extern crate alloc;

use core::{
    mem::MaybeUninit,
    task::{Context, Waker},
};

use alloc::{collections::VecDeque, sync::Arc, task::Wake};
use bitflags::bitflags;
use linux_raw_sys::general::*;
use kspin::SpinNoIrq;
use spin::Lazy;

bitflags! {
    /// I/O events.
    #[derive(Debug, Clone, Copy)]
    pub struct IoEvents: u32 {
        /// Available for read
        const IN     = POLLIN;
        /// Urgent data for read
        const PRI    = POLLPRI;
        /// Available for write
        const OUT    = POLLOUT;

        /// Error condition
        const ERR    = POLLERR;
        /// Hang up
        const HUP    = POLLHUP;
        /// Invalid request
        const NVAL   = POLLNVAL;

        /// Equivalent to [`IN`](Self::IN)
        const RDNORM = POLLRDNORM;
        /// Priority band data can be read
        const RDBAND = POLLRDBAND;
        /// Equivalent to [`OUT`](Self::OUT)
        const WRNORM = POLLWRNORM;
        /// Priority data can be written
        const WRBAND = POLLWRBAND;

        /// Message
        const MSG    = POLLMSG;
        /// Remove
        const REMOVE = POLLREMOVE;
        /// Stream socket peer closed connection, or shut down writing half of connection.
        const RDHUP  = POLLRDHUP;

        /// Events that are always polled even without specifying them.
        const ALWAYS_POLL = Self::ERR.bits() | Self::HUP.bits();
    }
}

/// Trait for types that can be polled for I/O events.
pub trait Pollable {
    /// Polls for I/O events.
    fn poll(&self) -> IoEvents;

    /// Registers wakers for I/O events.
    fn register(&self, context: &mut Context<'_>, events: IoEvents);

    /// Removes a previously registered waker when the wait completes or is
    /// cancelled, so stale waiters do not accumulate or cause spurious wakes.
    fn unregister(&self, _waker: &Waker, _events: IoEvents) {}
}

const WAKE_CHUNK: usize = 32;

struct Inner {
    wakers: VecDeque<Waker>,
}

impl Inner {
    fn new() -> Self {
        Self {
            wakers: VecDeque::new(),
        }
    }

    fn contains(&self, waker: &Waker) -> bool {
        self.wakers.iter().any(|entry| entry.will_wake(waker))
    }

    fn register(&mut self, waker: &Waker) {
        if !self.contains(waker) {
            self.wakers.push_back(waker.clone());
        }
    }

    fn unregister(&mut self, waker: &Waker) -> Option<Waker> {
        let index = self.wakers.iter().position(|entry| entry.will_wake(waker))?;
        self.wakers.remove(index)
    }
}

/// Removes a waker from a [`Pollable`] when dropped, so completed or cancelled
/// waits do not leave stale registrations behind.
pub struct PollGuard<'a, P: Pollable> {
    pollable: &'a P,
    events: IoEvents,
    waker: Option<Waker>,
}

impl<'a, P: Pollable> PollGuard<'a, P> {
    /// Creates a guard for the given pollable and interest mask. No waker is
    /// unregistered until [`PollGuard::arm`] is called.
    pub fn new(pollable: &'a P, events: IoEvents) -> Self {
        Self {
            pollable,
            events,
            waker: None,
        }
    }

    /// Records that `waker` is registered for the guarded interest events.
    pub fn arm(&mut self, waker: &Waker) {
        if self
            .waker
            .as_ref()
            .is_some_and(|registered| registered.will_wake(waker))
        {
            return;
        }
        if let Some(old) = self.waker.replace(waker.clone()) {
            self.pollable.unregister(&old, self.events);
        }
    }
}

impl<P: Pollable> Drop for PollGuard<'_, P> {
    fn drop(&mut self) {
        if let Some(waker) = self.waker.take() {
            self.pollable.unregister(&waker, self.events);
        }
    }
}

/// A data structure for waking up tasks that are waiting for I/O events.
pub struct PollSet(Lazy<SpinNoIrq<Inner>>);

impl Default for PollSet {
    fn default() -> Self {
        Self::new()
    }
}

impl PollSet {
    /// Creates a new empty [`PollSet`].
    pub const fn new() -> Self {
        Self(Lazy::new(|| SpinNoIrq::new(Inner::new())))
    }

    /// Registers a waker if it is not already present.
    pub fn register(&self, waker: &Waker) {
        let mut inner = self.0.lock();
        inner.register(waker);
    }

    /// Removes a registered waker without waking it.
    pub fn unregister(&self, waker: &Waker) {
        let removed = {
            let mut inner = self.0.lock();
            inner.unregister(waker)
        };
        drop(removed);
    }

    /// Wakes up all registered wakers.
    pub fn wake(&self) -> usize {
        // Pop a snapshot of the queue in small inline chunks and wake outside
        // the lock. The VecDeque capacity is retained (no allocation or
        // deallocation in IRQ context), and new registrations appended at the
        // back are left for future events while every pre-existing waiter is
        // woken at most once.
        let target = {
            let inner = self.0.lock();
            inner.wakers.len()
        };
        let mut total = 0usize;
        while total < target {
            let mut wakers = MaybeUninit::<[MaybeUninit<Waker>; WAKE_CHUNK]>::uninit();
            let slots = wakers.as_mut_ptr() as *mut MaybeUninit<Waker>;
            let count = {
                let mut inner = self.0.lock();
                let count = (target - total).min(WAKE_CHUNK).min(inner.wakers.len());
                for i in 0..count {
                    let waker = inner.wakers.pop_front().expect("waker queue length checked");
                    // SAFETY: the buffer has WAKE_CHUNK slots and i < count.
                    unsafe { slots.add(i).write(MaybeUninit::new(waker)) };
                }
                count
            };
            if count == 0 {
                break;
            }
            for i in 0..count {
                // SAFETY: slots[0..count] were initialized from live wakers.
                unsafe { (*slots.add(i)).assume_init_read() }.wake();
            }
            total += count;
        }
        total
    }
}

impl Drop for PollSet {
    fn drop(&mut self) {
        // Ensure all entries are dropped
        self.wake();
    }
}

/// Tracks a waker registered directly into a [`PollSet`] and removes it when
/// dropped, preventing stale waiters when a direct wait completes or cancels.
pub struct PollSetGuard<'a> {
    set: &'a PollSet,
    waker: Option<Waker>,
}

impl<'a> PollSetGuard<'a> {
    /// Creates an unarmed guard for `set`.
    pub fn new(set: &'a PollSet) -> Self {
        Self { set, waker: None }
    }

    /// Records that `waker` has been registered into the guarded set.
    pub fn arm(&mut self, waker: &Waker) {
        if self
            .waker
            .as_ref()
            .is_some_and(|registered| registered.will_wake(waker))
        {
            return;
        }
        if let Some(old) = self.waker.replace(waker.clone()) {
            self.set.unregister(&old);
        }
    }
}

impl Drop for PollSetGuard<'_> {
    fn drop(&mut self) {
        if let Some(waker) = self.waker.take() {
            self.set.unregister(&waker);
        }
    }
}

impl Wake for PollSet {
    fn wake(self: Arc<Self>) {
        self.as_ref().wake();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.as_ref().wake();
    }
}
