//! Futex implementation.

use alloc::{
    collections::{btree_map::BTreeMap, vec_deque::VecDeque},
    sync::{Arc, Weak},
};
use core::{
    future::poll_fn,
    mem,
    ops::Deref,
    task::{Poll, Waker},
};

use axerrno::AxResult;
use axhal::time::TimeValue;
use axsync::Mutex;
use axtask::{
    current,
    future::{self, block_on, interruptible},
};
use hashbrown::HashMap;
use kspin::SpinNoIrq;
use memory_addr::VirtAddr;

use crate::{
    mm::{AddrSpace, Backend, SharedPages},
    task::AsThread,
};

enum WaitState {
    Queued(Weak<WaitQueue>),
    Woken,
    Cancelled,
}

struct Waiter {
    state: SpinNoIrq<WaitState>,
    waker: Waker,
    bitset: u32,
}

impl Waiter {
    fn finish(&self) -> bool {
        let old = mem::replace(&mut *self.state.lock(), WaitState::Cancelled);
        match old {
            WaitState::Woken => true,
            WaitState::Queued(queue) => {
                if let Some(queue) = queue.upgrade() {
                    queue.queue.lock().retain(|w| !core::ptr::eq(&**w, self));
                }
                false
            }
            WaitState::Cancelled => unreachable!(),
        }
    }
}

/// Wait queue used by futex.
#[derive(Default)]
pub struct WaitQueue {
    queue: SpinNoIrq<VecDeque<Arc<Waiter>>>,
}
impl WaitQueue {
    /// Tests the futex value and registers a waiter under the queue lock.
    /// `deadline` is an absolute deadline in the timer runtime's wall clock.
    pub fn wait_if(
        self: &Arc<Self>,
        bitset: u32,
        deadline: Option<TimeValue>,
        condition: impl FnOnce() -> AxResult<bool>,
    ) -> AxResult<bool> {
        let mut condition = Some(condition);
        let mut waiter: Option<Arc<Waiter>> = None;
        let result = block_on(interruptible(future::timeout_at(
            deadline,
            poll_fn(|cx| {
                if let Some(cond) = condition.take() {
                    let mut queue = self.queue.lock();
                    if !cond()? {
                        return Poll::Ready(Ok(false));
                    }
                    let new_waiter = Arc::new(Waiter {
                        state: SpinNoIrq::new(WaitState::Queued(Arc::downgrade(self))),
                        waker: cx.waker().clone(),
                        bitset,
                    });
                    queue.push_back(new_waiter.clone());
                    waiter = Some(new_waiter);
                } else if let Some(waiter) = &waiter
                    && matches!(*waiter.state.lock(), WaitState::Woken)
                {
                    return Poll::Ready(Ok(true));
                }
                Poll::Pending
            }),
        )));
        // A concurrent wake that claimed this waiter before cancellation wins.
        if waiter.is_some_and(|waiter| waiter.finish()) {
            return Ok(true);
        }
        result??
    }

    /// Wakes up at most `count` tasks whose bitset intersects with `mask`.
    pub fn wake(&self, count: usize, mask: u32) -> usize {
        let mut woke = 0;
        self.queue.lock().retain(|waiter| {
            let mut state = waiter.state.lock();
            if matches!(*state, WaitState::Cancelled) {
                return false;
            }
            if woke == count || waiter.bitset & mask == 0 {
                return true;
            }
            *state = WaitState::Woken;
            waiter.waker.wake_by_ref();
            woke += 1;
            false
        });
        woke
    }

    fn is_empty(&self) -> bool {
        self.queue.lock().is_empty()
    }

    /// Requeues at most `count` live waiters.
    pub fn requeue(self: &Arc<Self>, count: usize, target: &Arc<Self>) -> usize {
        if Arc::ptr_eq(self, target) {
            let mut queue = self.queue.lock();
            queue.retain(|w| !matches!(*w.state.lock(), WaitState::Cancelled));
            let count = count.min(queue.len());
            queue.rotate_left(count);
            return count;
        }
        let (mut from, mut to);
        // Acquire the two queue locks in the same order in both directions.
        if Arc::as_ptr(self) < Arc::as_ptr(target) {
            from = self.queue.lock();
            to = target.queue.lock();
        } else {
            to = target.queue.lock();
            from = self.queue.lock();
        }
        let mut moved = 0;
        while moved < count {
            let Some(waiter) = from.pop_front() else {
                break;
            };
            {
                let mut state = waiter.state.lock();
                if matches!(*state, WaitState::Cancelled) {
                    continue;
                }
                *state = WaitState::Queued(Arc::downgrade(target));
            }
            to.push_back(waiter);
            moved += 1;
        }
        moved
    }
}

/// A key that uniquely identifies a futex in the system.
pub enum FutexKey {
    /// A futex that is private to the current process.
    Private {
        /// The memory address of the futex.
        address: usize,
    },

    /// A futex in a shared memory region.
    Shared {
        /// The offset of the futex within the shared memory region.
        offset: usize,
        /// The shared memory region.
        region: Result<Weak<SharedPages>, Weak<()>>,
    },
}

impl FutexKey {
    /// Creates a new `FutexKey`.
    pub fn new(aspace: &AddrSpace, address: usize) -> Self {
        if let Some(area) = aspace.find_area(VirtAddr::from_usize(address)) {
            match area.backend() {
                Backend::Shared(backend) => {
                    return Self::Shared {
                        offset: address - area.start().as_usize(),
                        region: Ok(Arc::downgrade(backend.pages())),
                    };
                }
                Backend::File(file) => {
                    return Self::Shared {
                        offset: address - area.start().as_usize(),
                        region: Err(file.futex_handle()),
                    };
                }
                _ => {}
            }
        }
        Self::Private { address }
    }

    /// Shortcut to create a `FutexKey` for the current task's address space.
    pub fn new_current(address: usize) -> Self {
        Self::new(&current().as_thread().proc_data.aspace.lock(), address)
    }

    fn as_usize(&self) -> usize {
        match self {
            FutexKey::Private { address } => *address,
            FutexKey::Shared { offset, .. } => *offset,
        }
    }
}

/// A table mapping memory addresses to futex wait queues.
pub struct FutexTable(Mutex<HashMap<usize, Arc<WaitQueue>>>);

impl FutexTable {
    /// Creates a new `FutexTable`.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Mutex::new(HashMap::new()))
    }

    /// Checks if the futex table is empty.
    pub fn is_empty(&self) -> bool {
        self.0.lock().is_empty()
    }

    /// Gets the wait queue associated with the given address.
    pub fn get(&self, key: &FutexKey) -> Option<FutexGuard<'_>> {
        let key = key.as_usize();
        let entry = self.0.lock().get(&key).cloned()?;
        Some(FutexGuard {
            table: self,
            key,
            inner: entry,
        })
    }

    /// Gets the wait queue associated with the given address, or inserts a a
    /// new one if it doesn't exist.
    pub fn get_or_insert(&self, key: &FutexKey) -> FutexGuard<'_> {
        let key = key.as_usize();
        let mut table = self.0.lock();
        let entry = table
            .entry(key)
            .or_insert_with(|| Arc::new(WaitQueue::default()));
        FutexGuard {
            table: self,
            key,
            inner: entry.clone(),
        }
    }
}

#[doc(hidden)]
pub struct FutexGuard<'a> {
    table: &'a FutexTable,
    key: usize,
    inner: Arc<WaitQueue>,
}

impl Deref for FutexGuard<'_> {
    type Target = Arc<WaitQueue>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl Drop for FutexGuard<'_> {
    fn drop(&mut self) {
        let mut table = self.table.0.lock();
        if Arc::strong_count(&self.inner) == 2 && self.inner.is_empty() {
            table.remove(&self.key);
        }
    }
}

struct FutexTables {
    map: BTreeMap<usize, Arc<FutexTable>>,
    operations: usize,
}
impl FutexTables {
    const fn new() -> Self {
        Self {
            map: BTreeMap::new(),
            operations: 0,
        }
    }

    fn get_or_insert(&mut self, key: usize) -> Arc<FutexTable> {
        self.operations += 1;
        if self.operations == 100 {
            self.operations = 0;
            self.map
                .retain(|_, table| Arc::strong_count(table) > 1 || !table.is_empty());
        }
        self.map
            .entry(key)
            .or_insert_with(|| Arc::new(FutexTable::new()))
            .clone()
    }
}

static SHARED_FUTEX_TABLES: Mutex<FutexTables> = Mutex::new(FutexTables::new());

/// Returns the futex table for the given key.
pub fn futex_table_for(key: &FutexKey) -> Arc<FutexTable> {
    match key {
        FutexKey::Private { .. } => current().as_thread().proc_data.futex_table.clone(),
        FutexKey::Shared { region, .. } => {
            let ptr = match region {
                Ok(pages) => Weak::as_ptr(pages) as usize,
                Err(key) => Weak::as_ptr(key) as usize,
            };
            SHARED_FUTEX_TABLES.lock().get_or_insert(ptr)
        }
    }
}
