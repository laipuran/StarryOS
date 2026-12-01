use alloc::vec::Vec;

use axerrno::{AxError, AxResult, LinuxError};
use axfs_ng_vfs::NodeType;
use axio::Seek;
use kspin::SpinNoPreempt;
use linux_raw_sys::general::{F_RDLCK, F_UNLCK, F_WRLCK, flock64};
use starry_process::Pid;

use super::{File, FileLike};

#[derive(Clone)]
struct RecordLock {
    device: u64,
    inode: u64,
    pid: Pid,
    start: u64,
    end: Option<u64>,
    kind: i16,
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

fn lock_range(file: &dyn FileLike, lock: &flock64) -> AxResult<(u64, Option<u64>)> {
    let base = match lock.l_whence as u32 {
        0 => 0i128, // SEEK_SET
        1 => {
            let file = file
                .downcast_ref::<File>()
                .ok_or(AxError::BadFileDescriptor)?;
            let mut inner = file.inner();
            inner.seek(axio::SeekFrom::Current(0))? as i128
        }
        2 => file.stat()?.size as i128, // SEEK_END
        _ => return Err(AxError::InvalidInput),
    };
    let start = base + lock.l_start as i128;
    let (start, end) = if lock.l_len < 0 {
        (start + lock.l_len as i128, Some(start))
    } else if lock.l_len == 0 {
        (start, None)
    } else {
        (start, Some(start + lock.l_len as i128))
    };
    if start < 0 || end.is_some_and(|end| end < start || end > u64::MAX as i128) {
        return Err(AxError::InvalidInput);
    }
    Ok((start as u64, end.map(|end| end as u64)))
}

fn overlaps(a_start: u64, a_end: Option<u64>, b_start: u64, b_end: Option<u64>) -> bool {
    !a_end.is_some_and(|end| end <= b_start) && !b_end.is_some_and(|end| end <= a_start)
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
    for waiting in &mut table.waiting {
        waiting.blockers.retain(|blocker| *blocker != pid);
    }
}

fn update_owned_locks(
    table: &mut LockTable,
    device: u64,
    inode: u64,
    pid: Pid,
    start: u64,
    end: Option<u64>,
    kind: i16,
) {
    let mut replacements = Vec::new();
    table.locks.retain(|existing| {
        if existing.device != device
            || existing.inode != inode
            || existing.pid != pid
            || !overlaps(existing.start, existing.end, start, end)
        {
            return true;
        }

        if existing.start < start {
            replacements.push(RecordLock {
                end: Some(start),
                ..existing.clone()
            });
        }
        if let Some(end) = end
            && existing.end.is_none_or(|old_end| old_end > end)
        {
            replacements.push(RecordLock {
                start: end,
                ..existing.clone()
            });
        }
        false
    });

    table.locks.extend(replacements);
    if kind != F_UNLCK as i16 {
        table.locks.push(RecordLock {
            device,
            inode,
            pid,
            start,
            end,
            kind,
        });
    }
}

/// Implements process-associated POSIX byte-range locks.
pub fn fcntl_record_lock(
    file: &dyn FileLike,
    pid: Pid,
    command: u32,
    lock: &mut flock64,
) -> AxResult<()> {
    let metadata = file.stat()?;
    if (metadata.mode >> 12) as u8 == NodeType::Directory as u8 {
        return Err(AxError::IsADirectory);
    }
    let (start, end) = lock_range(file, lock)?;

    if command == linux_raw_sys::general::F_GETLK {
        if lock.l_type != F_RDLCK as i16 && lock.l_type != F_WRLCK as i16 {
            return Err(AxError::InvalidInput);
        }
        let table = RECORD_LOCKS.lock();
        if let Some(conflict) = table.locks.iter().find(|existing| {
            existing.device == metadata.dev
                && existing.inode == metadata.ino
                && existing.pid != pid
                && (lock.l_type == F_WRLCK as i16 || existing.kind == F_WRLCK as i16)
                && overlaps(existing.start, existing.end, start, end)
        }) {
            lock.l_type = conflict.kind;
            lock.l_whence = 0;
            lock.l_start = conflict.start as _;
            lock.l_len = conflict.end.map_or(0, |end| (end - conflict.start) as _);
            lock.l_pid = conflict.pid as _;
        } else {
            lock.l_type = F_UNLCK as i16;
            lock.l_pid = 0;
        }
        return Ok(());
    }

    if lock.l_type != F_RDLCK as i16
        && lock.l_type != F_WRLCK as i16
        && lock.l_type != F_UNLCK as i16
    {
        return Err(AxError::InvalidInput);
    }

    loop {
        let mut table = RECORD_LOCKS.lock();
        if lock.l_type == F_UNLCK as i16 {
            update_owned_locks(
                &mut table,
                metadata.dev,
                metadata.ino,
                pid,
                start,
                end,
                F_UNLCK as i16,
            );
            remove_waiter(&mut table, pid);
            return Ok(());
        }

        let mut blockers = table
            .locks
            .iter()
            .filter(|existing| {
                existing.device == metadata.dev
                    && existing.inode == metadata.ino
                    && existing.pid != pid
                    && (lock.l_type == F_WRLCK as i16 || existing.kind == F_WRLCK as i16)
                    && overlaps(existing.start, existing.end, start, end)
            })
            .map(|existing| existing.pid)
            .collect::<Vec<_>>();
        blockers.sort_unstable();
        blockers.dedup();

        if blockers.is_empty() {
            remove_waiter(&mut table, pid);
            update_owned_locks(
                &mut table,
                metadata.dev,
                metadata.ino,
                pid,
                start,
                end,
                lock.l_type,
            );
            return Ok(());
        }

        if command == linux_raw_sys::general::F_SETLK {
            return Err(AxError::WouldBlock);
        }

        if blockers
            .iter()
            .any(|blocker| has_path(&table, *blocker, pid, &mut Vec::new()))
        {
            remove_waiter(&mut table, pid);
            return Err(AxError::from(LinuxError::EDEADLK));
        }

        remove_waiter(&mut table, pid);
        table.waiting.push(WaitingLock { pid, blockers });
        drop(table);
        axtask::yield_now();
    }
}

/// Releases all locks owned by a process when its final thread exits.
pub fn release_process_locks(pid: Pid) {
    let mut table = RECORD_LOCKS.lock();
    table.locks.retain(|lock| lock.pid != pid);
    remove_waiter(&mut table, pid);
}
