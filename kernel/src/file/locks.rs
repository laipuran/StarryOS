use alloc::vec::Vec;
use core::{
    future::poll_fn,
    ptr,
    sync::atomic::{AtomicBool, Ordering as AtomicOrdering, Ordering},
    task::{Poll, Waker},
};

use axerrno::{AxError, AxResult, LinuxError};
use axfs::FileFlags;
use axpoll::{PollSet, PollSetGuard};
use axtask::future::{block_on, interruptible};
use kspin::SpinNoPreempt;
use linux_raw_sys::general::{
    F_GETLK, F_OFD_GETLK, F_OFD_SETLK, F_OFD_SETLKW, F_RDLCK, F_SETLK, F_UNLCK, F_WRLCK, flock64,
};
use starry_process::Pid;

use super::{Directory, File, FileLike, Pipe, flock::LockKey};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Process(Pid),
    Description(usize),
}

/// The containing file is Arc-owned before its first lock operation. Its
/// address stays unique until the final reference releases these locks.
#[derive(Default)]
pub(super) struct OfdLocks(AtomicBool);

impl OfdLocks {
    fn owner(&self) -> Owner {
        Owner::Description(ptr::from_ref(self).addr())
    }
}

impl Drop for OfdLocks {
    fn drop(&mut self) {
        if *self.0.get_mut() {
            release_locks(self.owner(), None);
        }
    }
}

#[derive(Clone, Copy)]
struct RecordLock {
    key: LockKey,
    owner: Owner,
    start: u64,
    end: u64, // Exclusive; OFFSET_END denotes a lock through EOF.
    kind: i16,
}

const OFFSET_END: u64 = i64::MAX as u64 + 1;

impl RecordLock {
    fn conflicts(&self, other: &Self) -> bool {
        self.key == other.key
            && self.owner != other.owner
            && (self.kind == F_WRLCK as i16 || other.kind == F_WRLCK as i16)
            && self.start < other.end
            && other.start < self.end
    }
}

struct WaitingLock {
    pid: Pid,
    blockers: Vec<Pid>,
}

#[derive(Default)]
struct LockTable {
    locks: Vec<RecordLock>,
    waiting: Vec<WaitingLock>,
}

static RECORD_LOCKS: SpinNoPreempt<LockTable> = SpinNoPreempt::new(LockTable {
    locks: Vec::new(),
    waiting: Vec::new(),
});
static RECORD_CHANGED: PollSet = PollSet::new();
static RECORD_LOCKS_ACTIVE: AtomicBool = AtomicBool::new(false);

fn lock_range(file: &dyn FileLike, lock: &flock64) -> AxResult<(u64, u64)> {
    let base = match lock.l_whence {
        0 => 0,
        1 => file
            .downcast_ref::<File>()
            .ok_or(AxError::BadFileDescriptor)?
            .seek(axio::SeekFrom::Current(0))?,
        2 => file.stat()?.size,
        _ => return Err(AxError::InvalidInput),
    };
    let start = i128::from(base) + i128::from(lock.l_start);
    let len = i128::from(lock.l_len);
    let (start, end) = if len < 0 {
        (start + len, start)
    } else if len == 0 {
        (start, i128::from(OFFSET_END))
    } else {
        (start, start + len)
    };
    if start < 0 {
        return Err(AxError::InvalidInput);
    }
    if start >= i128::from(OFFSET_END) || end > i128::from(OFFSET_END) {
        return Err(AxError::from(LinuxError::EOVERFLOW));
    }
    Ok((start as u64, end as u64))
}

fn has_path(table: &LockTable, from: Pid, target: Pid, visited: &mut Vec<Pid>) -> bool {
    if from == target {
        return true;
    }
    if visited.contains(&from) {
        return false;
    }
    visited.push(from);
    table
        .waiting
        .iter()
        .find(|waiting| waiting.pid == from)
        .is_some_and(|waiting| {
            waiting
                .blockers
                .iter()
                .any(|next| has_path(table, *next, target, visited))
        })
}

fn remove_waiter(table: &mut LockTable, pid: Pid) {
    table.waiting.retain(|waiting| waiting.pid != pid);
    if table.locks.is_empty() && table.waiting.is_empty() {
        RECORD_LOCKS_ACTIVE.store(false, AtomicOrdering::Relaxed);
    }
}

fn update_owned_locks(table: &mut LockTable, mut request: RecordLock) {
    // One owner has disjoint ranges. Only a cut strictly inside one range
    // needs a second fragment; trim all other overlaps in place.
    let mut right = None;
    table.locks.retain_mut(|old| {
        if old.key != request.key || old.owner != request.owner {
            return true;
        }
        if old.kind == request.kind && old.start <= request.end && request.start <= old.end {
            request.start = request.start.min(old.start);
            request.end = request.end.max(old.end);
            return false;
        }
        if old.end <= request.start || request.end <= old.start {
            return true;
        }
        if old.start < request.start {
            if old.end > request.end {
                right = Some(RecordLock {
                    start: request.end,
                    ..*old
                });
            }
            old.end = request.start;
            return true;
        }
        if old.end > request.end {
            old.start = request.end;
            return true;
        }
        false
    });
    if let Some(right) = right {
        table.locks.push(right);
    }
    if request.kind != F_UNLCK as i16 {
        table.locks.push(request);
        RECORD_LOCKS_ACTIVE.store(true, AtomicOrdering::Relaxed);
    } else if table.locks.is_empty() && table.waiting.is_empty() {
        RECORD_LOCKS_ACTIVE.store(false, AtomicOrdering::Relaxed);
    }
}

fn lock_target(file: &dyn FileLike) -> AxResult<(LockKey, &OfdLocks)> {
    if let Some(file) = file.downcast_ref::<File>() {
        Ok((file.inner().location().into(), &file.ofd_locks))
    } else if let Some(pipe) = file.downcast_ref::<Pipe>() {
        Ok((pipe.lock_key(), &pipe.ofd_locks))
    } else if file.is::<Directory>() {
        Err(AxError::IsADirectory)
    } else {
        Err(AxError::Unsupported)
    }
}

fn release_locks(owner: Owner, key: Option<LockKey>) {
    let mut table = RECORD_LOCKS.lock();
    let before = table.locks.len();
    table
        .locks
        .retain(|l| l.owner != owner || key.is_some_and(|key| key != l.key));
    if table.locks.len() != before {
        RECORD_CHANGED.wake();
    }
    if table.locks.is_empty() && table.waiting.is_empty() {
        RECORD_LOCKS_ACTIVE.store(false, AtomicOrdering::Relaxed);
    }
}

/// Closing any descriptor for the inode releases this process's POSIX locks,
/// even if a dup or a separate open still refers to the file.
pub(super) fn release_on_close(file: &dyn FileLike, pid: Pid) {
    if !RECORD_LOCKS_ACTIVE.load(AtomicOrdering::Relaxed) {
        return;
    }
    if let Ok((key, _)) = lock_target(file) {
        release_locks(Owner::Process(pid), Some(key));
    }
}

/// POSIX and open-file-description byte-range locks share the conflict table.
pub fn fcntl_record_lock(
    file: &dyn FileLike,
    pid: Pid,
    command: u32,
    lock: &mut flock64,
) -> AxResult<()> {
    let query = matches!(command, F_GETLK | F_OFD_GETLK);
    let ofd = matches!(command, F_OFD_GETLK | F_OFD_SETLK | F_OFD_SETLKW);
    let kind = lock.l_type;
    if (ofd && lock.l_pid != 0)
        || (kind != F_RDLCK as i16 && kind != F_WRLCK as i16 && (query || kind != F_UNLCK as i16))
    {
        return Err(AxError::InvalidInput);
    }
    if file.is_path_only() {
        return Err(AxError::BadFileDescriptor);
    }
    let (start, end) = lock_range(file, lock)?;
    let (key, description) = lock_target(file)?;
    if !query && kind != F_UNLCK as i16 {
        let write = kind == F_WRLCK as i16;
        if let Some(file) = file.downcast_ref::<File>() {
            file.inner().access(if write {
                FileFlags::WRITE
            } else {
                FileFlags::READ
            })?;
        } else if file
            .downcast_ref::<Pipe>()
            .is_some_and(|p| p.is_write() != write)
        {
            return Err(AxError::BadFileDescriptor);
        }
    }
    let request = RecordLock {
        key,
        owner: if ofd {
            description.owner()
        } else {
            Owner::Process(pid)
        },
        start,
        end,
        kind,
    };
    if query {
        let table = RECORD_LOCKS.lock();
        if let Some(conflict) = table
            .locks
            .iter()
            .filter(|l| request.conflicts(l))
            .min_by_key(|l| l.start)
        {
            lock.l_type = conflict.kind;
            lock.l_whence = 0;
            lock.l_start = conflict.start as _;
            lock.l_len = if conflict.end == OFFSET_END {
                0
            } else {
                (conflict.end - conflict.start) as _
            };
            lock.l_pid = match conflict.owner {
                Owner::Process(pid) => pid as _,
                Owner::Description(_) => -1,
            };
        } else {
            lock.l_type = F_UNLCK as i16;
        }
        return Ok(());
    }

    let try_lock = |waker: Option<(&Waker, &mut PollSetGuard<'_>)>| {
        let mut table = RECORD_LOCKS.lock();
        if kind == F_UNLCK as i16 || !table.locks.iter().any(|l| request.conflicts(l)) {
            if ofd && kind != F_UNLCK as i16 {
                description.0.store(true, Ordering::Relaxed);
            }
            update_owned_locks(&mut table, request);
            // An unlock or a downgrade may let other owners proceed.
            if kind != F_WRLCK as i16 {
                RECORD_CHANGED.wake();
            }
            return Poll::Ready(Ok(()));
        }
        if matches!(command, F_SETLK | F_OFD_SETLK) {
            return Poll::Ready(Err(AxError::WouldBlock));
        }
        let Some((waker, guard)) = waker else {
            return Poll::Pending;
        };
        // Only POSIX locks have process owners for deadlock detection.
        if !ofd {
            let mut blockers = table
                .locks
                .iter()
                .filter(|l| request.conflicts(l))
                .filter_map(|l| match l.owner {
                    Owner::Process(pid) => Some(pid),
                    Owner::Description(_) => None,
                })
                .collect::<Vec<_>>();
            blockers.sort_unstable();
            blockers.dedup();
            remove_waiter(&mut table, pid);
            if blockers
                .iter()
                .any(|blocker| has_path(&table, *blocker, pid, &mut Vec::new()))
            {
                return Poll::Ready(Err(AxError::from(LinuxError::EDEADLK)));
            }
            table.waiting.push(WaitingLock { pid, blockers });
        }
        // Register while holding the same lock that protects the conflict.
        RECORD_CHANGED.register(waker);
        guard.arm(waker);
        Poll::Pending
    };
    if let Poll::Ready(result) = try_lock(None) {
        return result;
    }
    let mut guard = PollSetGuard::new(&RECORD_CHANGED);
    let result = block_on(interruptible(poll_fn(|cx| {
        try_lock(Some((cx.waker(), &mut guard)))
    })));
    if !ofd {
        remove_waiter(&mut RECORD_LOCKS.lock(), pid);
    }
    result?
}

/// Releases all locks owned by a process when its final thread exits.
pub fn release_process_locks(pid: Pid) {
    release_locks(Owner::Process(pid), None);
    remove_waiter(&mut RECORD_LOCKS.lock(), pid);
}
