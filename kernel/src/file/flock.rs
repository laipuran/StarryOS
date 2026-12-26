use alloc::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};
use core::{
    future::poll_fn,
    ptr,
    task::{Poll, Waker},
};

use axerrno::{AxError, AxResult};
use axfs_ng_vfs::Location;
use axpoll::{PollSet, PollSetGuard};
use axtask::future::{block_on, interruptible};
use kspin::SpinNoPreempt;
use linux_raw_sys::general::{LOCK_EX, LOCK_MAND, LOCK_NB, LOCK_SH, LOCK_UN};

use super::{Directory, File, Pipe, get_file_like};

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) enum LockKey {
    Inode { filesystem: usize, inode: u64 },
    Pipe(usize),
}

impl From<&Location> for LockKey {
    fn from(location: &Location) -> Self {
        Self::Inode {
            filesystem: ptr::from_ref(location.filesystem()).cast::<()>().addr(),
            inode: location.inode(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Shared,
    Exclusive,
}

#[derive(Default)]
enum Holders {
    #[default]
    None,
    Shared(usize),
    Exclusive,
}

impl Holders {
    fn try_acquire(&mut self, mode: Mode) -> bool {
        match (&mut *self, mode) {
            (Self::None, Mode::Shared) => *self = Self::Shared(1),
            (Self::None, Mode::Exclusive) => *self = Self::Exclusive,
            (Self::Shared(n), Mode::Shared) => *n += 1,
            _ => return false,
        }
        true
    }

    fn release(&mut self) {
        match self {
            Self::Exclusive | Self::Shared(1) => *self = Self::None,
            Self::Shared(n) => *n -= 1,
            Self::None => unreachable!(),
        }
    }
}

struct FlockState {
    key: LockKey,
    holders: SpinNoPreempt<Holders>,
    changed: PollSet,
}

static LOCKS: SpinNoPreempt<BTreeMap<LockKey, Weak<FlockState>>> =
    SpinNoPreempt::new(BTreeMap::new());

impl FlockState {
    fn get(key: LockKey) -> Arc<Self> {
        let mut locks = LOCKS.lock();
        if let Some(state) = locks.get(&key).and_then(Weak::upgrade) {
            return state;
        }
        let state = Arc::new(Self {
            key,
            holders: SpinNoPreempt::default(),
            changed: PollSet::new(),
        });
        locks.insert(key, Arc::downgrade(&state));
        state
    }
}

impl Drop for FlockState {
    fn drop(&mut self) {
        let mut locks = LOCKS.lock();
        if locks
            .get(&self.key)
            .is_some_and(|state| ptr::eq(state.as_ptr(), self))
        {
            locks.remove(&self.key);
        }
    }
}

struct HeldLock {
    state: Arc<FlockState>,
    mode: Mode,
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        self.state.holders.lock().release();
        self.state.changed.wake();
    }
}

/// Owned by the open file description, so dup and fork share the same lock.
#[derive(Default)]
pub(super) struct Flock(SpinNoPreempt<Option<HeldLock>>);

impl Flock {
    fn set(&self, key: LockKey, mode: Option<Mode>, nonblocking: bool) -> AxResult {
        let Some(mode) = mode else {
            drop(self.0.lock().take());
            return Ok(());
        };

        let state = FlockState::get(key);
        let try_acquire = |waker: Option<(&Waker, &mut PollSetGuard<'_>)>| {
            let mut held = self.0.lock();
            if held.as_ref().is_some_and(|lock| lock.mode == mode) {
                return true;
            }
            // Linux conversions drop the old lock before trying the new mode.
            drop(held.take());
            let mut holders = state.holders.lock();
            if holders.try_acquire(mode) {
                *held = Some(HeldLock {
                    state: Arc::clone(&state),
                    mode,
                });
                true
            } else {
                // Register while holding the same lock used to release a holder.
                if let Some((waker, guard)) = waker {
                    state.changed.register(waker);
                    guard.arm(waker);
                }
                false
            }
        };

        if try_acquire(None) {
            return Ok(());
        }
        if nonblocking {
            return Err(AxError::WouldBlock);
        }
        let mut guard = PollSetGuard::new(&state.changed);
        block_on(interruptible(poll_fn(|cx| {
            if try_acquire(Some((cx.waker(), &mut guard))) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })))?;
        Ok(())
    }
}

pub(crate) fn flock(fd: i32, command: u32) -> AxResult {
    // Linux ignores the removed mandatory-lock commands.
    if command & LOCK_MAND != 0 {
        return Ok(());
    }
    let mode = match command & !LOCK_NB {
        LOCK_SH => Some(Mode::Shared),
        LOCK_EX => Some(Mode::Exclusive),
        LOCK_UN => None,
        _ => return Err(AxError::InvalidInput),
    };
    let file = get_file_like(fd)?;
    if file.is_path_only() {
        return Err(AxError::BadFileDescriptor);
    }
    let (owner, key) = if let Some(file) = file.downcast_ref::<File>() {
        (&file.flock, file.inner().location().into())
    } else if let Some(dir) = file.downcast_ref::<Directory>() {
        (&dir.flock, dir.inner().into())
    } else if let Some(pipe) = file.downcast_ref::<Pipe>() {
        (&pipe.flock, pipe.lock_key())
    } else {
        return Err(AxError::Unsupported);
    };
    owner.set(key, mode, command & LOCK_NB != 0)
}
