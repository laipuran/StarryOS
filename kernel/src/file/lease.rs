//! Opens are counted per inode. Only a granted lease needs a back-reference
//! to its open description, and it must not keep the last descriptor alive.

use alloc::{
    sync::{Arc, Weak},
    vec::Vec,
};
use core::{
    future::poll_fn,
    sync::atomic::{AtomicU32, Ordering},
    task::Poll,
    time::Duration,
};

use axerrno::{AxError, AxResult};
use axfs_ng_vfs::{Location, NodeType};
use axhal::time::monotonic_time;
use axpoll::{PollSet, PollSetGuard};
use axtask::future::{block_on, interruptible, timeout};
use hashbrown::HashMap;
use kspin::SpinNoPreempt;
use linux_raw_sys::general::{F_RDLCK, F_UNLCK, F_WRLCK, POLL_MSG};

use super::{File, flock::LockKey};

pub(crate) static BREAK_SECONDS: AtomicU32 = AtomicU32::new(45);

struct Break {
    target: u32,
    deadline: Option<Duration>,
}

struct Holder {
    file: Weak<File>,
    fd: i32,
    kind: u32,
    pending: Option<Break>,
}

#[derive(Default)]
struct Inode {
    opens: usize,
    writers: usize,
    holders: Vec<Holder>,
}

impl Inode {
    fn expire(&mut self, now: Duration) {
        self.holders.retain_mut(|holder| {
            if let Some(pending) = &holder.pending
                && pending.deadline.is_some_and(|deadline| deadline <= now)
            {
                holder.kind = pending.target;
                holder.pending = None;
            }
            holder.kind != F_UNLCK
        });
    }

    fn conflicts(&self, write: bool) -> bool {
        self.holders.iter().any(|h| write || h.kind == F_WRLCK)
    }
}

static LEASES: SpinNoPreempt<Option<HashMap<LockKey, Inode>>> = SpinNoPreempt::new(None);
// Both registration and wake are protected against preemption by LEASES.
static CHANGED: PollSet = PollSet::new();

pub(crate) struct Lease {
    key: LockKey,
    writable: bool,
}

impl Lease {
    pub(crate) fn open(
        loc: &Location,
        writable: bool,
        truncate: bool,
        nonblock: bool,
    ) -> AxResult<Option<Self>> {
        if loc.node_type() != NodeType::RegularFile {
            return Ok(None);
        }
        let key = loc.into();
        let write = writable || truncate;
        let mut notifications = Vec::new();
        loop {
            let mut guard = LEASES.lock();
            let leases = guard.get_or_insert_with(HashMap::new);
            let inode = leases.entry(key).or_default();
            if !inode.holders.is_empty() {
                inode.expire(monotonic_time());
            }
            if !inode.conflicts(write) {
                inode.opens += 1;
                inode.writers += usize::from(writable);
                return Ok(Some(Self { key, writable }));
            }
            let target = if write { F_UNLCK } else { F_RDLCK };
            let seconds = BREAK_SECONDS.load(Ordering::Relaxed);
            let now = monotonic_time();
            let mut next = None;
            for holder in &mut inode.holders {
                if !write && holder.kind != F_WRLCK {
                    continue;
                }
                if let Some(pending) = &mut holder.pending {
                    // A writer can escalate a pending downgrade, never the reverse.
                    if write && pending.target != F_UNLCK {
                        pending.target = F_UNLCK;
                        notifications.push((holder.file.clone(), holder.fd));
                    }
                } else {
                    holder.pending = Some(Break {
                        target,
                        deadline: (seconds != 0).then(|| now + Duration::from_secs(seconds.into())),
                    });
                    notifications.push((holder.file.clone(), holder.fd));
                }
                if let Some(deadline) = holder.pending.as_ref().and_then(|p| p.deadline) {
                    next = Some(next.map_or(deadline, |d: Duration| d.min(deadline)));
                }
            }
            drop(guard);
            for (file, fd) in notifications.drain(..) {
                if let Some(file) = file.upgrade() {
                    file.io_signals.notify(POLL_MSG, Some(fd));
                }
            }
            if nonblock {
                return Err(AxError::WouldBlock);
            }
            // Recheck after delivery, before parking. A new conflicting lease
            // must be processed by the outer loop rather than slept through.
            let mut guard = PollSetGuard::new(&CHANGED);
            let wait = poll_fn(|cx| {
                let mut leases = LEASES.lock();
                let Some(inode) = leases.as_mut().and_then(|map| map.get(&key)) else {
                    return Poll::Ready(());
                };
                if !inode.conflicts(write)
                    || inode.holders.iter().any(|h| {
                        (write || h.kind == F_WRLCK)
                            && h.pending
                                .as_ref()
                                .is_none_or(|p| write && p.target != F_UNLCK)
                    })
                {
                    return Poll::Ready(());
                }
                CHANGED.register(cx.waker());
                guard.arm(cx.waker());
                Poll::Pending
            });
            let remaining = next.map(|deadline| deadline.saturating_sub(monotonic_time()));
            if let Ok(result) = block_on(timeout(remaining, interruptible(wait))) {
                result?;
            }
        }
    }

    pub(crate) fn get(&self, file: &Arc<File>) -> u32 {
        let mut leases = LEASES.lock();
        let leases = leases.get_or_insert_with(HashMap::new);
        let inode = leases.get_mut(&self.key).unwrap();
        inode.expire(monotonic_time());
        inode
            .holders
            .iter()
            .find(|h| h.file.as_ptr() == Arc::as_ptr(file))
            .map_or(F_UNLCK, |h| h.pending.as_ref().map_or(h.kind, |p| p.target))
    }

    pub(crate) fn set(&self, file: &Arc<File>, fd: i32, kind: u32) -> AxResult {
        let mut leases = LEASES.lock();
        let leases = leases.get_or_insert_with(HashMap::new);
        let inode = leases.get_mut(&self.key).unwrap();
        inode.expire(monotonic_time());
        let index = inode
            .holders
            .iter()
            .position(|h| h.file.as_ptr() == Arc::as_ptr(file));
        match kind {
            F_UNLCK => {
                inode.holders.swap_remove(index.ok_or(AxError::WouldBlock)?);
                CHANGED.wake();
                return Ok(());
            }
            F_RDLCK if inode.writers > usize::from(self.writable && index.is_some()) => {
                return Err(AxError::WouldBlock);
            }
            F_WRLCK if inode.opens != 1 => return Err(AxError::WouldBlock),
            F_RDLCK | F_WRLCK => (),
            _ => return Err(AxError::InvalidInput),
        }
        if let Some(index) = index {
            let holder = &mut inode.holders[index];
            if holder.pending.as_ref().is_some_and(|p| p.target != kind) {
                return Err(AxError::WouldBlock);
            }
            holder.kind = kind;
            holder.pending = None;
            CHANGED.wake();
        } else {
            if inode.holders.iter().any(|h| h.pending.is_some()) {
                return Err(AxError::WouldBlock);
            }
            file.io_signals.default_lease_owner();
            inode.holders.push(Holder {
                file: Arc::downgrade(file),
                fd,
                kind,
                pending: None,
            });
        }
        Ok(())
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut leases = LEASES.lock();
        let leases = leases.get_or_insert_with(HashMap::new);
        let inode = leases.get_mut(&self.key).unwrap();
        inode.opens -= 1;
        inode.writers -= usize::from(self.writable);
        let before = inode.holders.len();
        inode.holders.retain(|h| h.file.strong_count() != 0);
        if before != inode.holders.len() {
            CHANGED.wake();
        }
        if inode.opens == 0 {
            leases.remove(&self.key);
        }
    }
}
