// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{sync::Arc, vec::Vec};
use core::{task::Context, time::Duration};

use axerrno::{AxError, AxResult};
use axhal::time::TimeValue;
use axpoll::{IoEvents, Pollable};
use axtask::future::{self, block_on, poll_io};
use linux_raw_sys::general::{POLLNVAL, pollfd, timespec};
use starry_signal::SignalSet;

use super::interrupted_now;
use crate::{
    file::{FileLike, get_file_like},
    mm::{UserConstPtr, UserPtr, nullable},
    syscall::signal::check_sigset_size,
    task::with_blocked_signals,
    time::TimeValueLike,
};

const STACK_POLL_FDS: usize = 8;

struct PollEntry {
    file: Arc<dyn FileLike>,
    events: IoEvents,
    index: usize,
}

// The inline slot array is intentionally larger than the fallback `Vec`
// handle; avoiding a heap allocation on every poll is the point.
#[allow(clippy::large_enum_variant)]
/// Resolved poll entries, kept inline for small fd counts so an immediately
/// ready or zero-timeout poll does not allocate.
enum PollEntries {
    Stack {
        slots: [Option<PollEntry>; STACK_POLL_FDS],
        len: usize,
    },
    Heap(Vec<PollEntry>),
}

impl PollEntries {
    fn new() -> Self {
        Self::Stack {
            slots: [const { None }; STACK_POLL_FDS],
            len: 0,
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Stack { len, .. } => *len,
            Self::Heap(entries) => entries.len(),
        }
    }

    fn get(&self, index: usize) -> &PollEntry {
        match self {
            Self::Stack { slots, .. } => slots[index].as_ref().unwrap(),
            Self::Heap(entries) => &entries[index],
        }
    }

    fn push(&mut self, entry: PollEntry) {
        match self {
            Self::Stack { slots, len } if *len < STACK_POLL_FDS => {
                slots[*len] = Some(entry);
                *len += 1;
            }
            Self::Stack { slots, len } => {
                let mut entries = Vec::with_capacity(*len + 1);
                for slot in slots.iter_mut() {
                    if let Some(entry) = slot.take() {
                        entries.push(entry);
                    }
                }
                entries.push(entry);
                *self = Self::Heap(entries);
            }
            Self::Heap(entries) => entries.push(entry),
        }
    }
}

impl Pollable for PollEntries {
    fn poll(&self) -> IoEvents {
        unreachable!()
    }

    fn register(&self, context: &mut Context<'_>, _events: IoEvents) {
        for index in 0..self.len() {
            let entry = self.get(index);
            entry.file.register(context, entry.events);
        }
    }

    fn unregister(&self, waker: &core::task::Waker, _events: IoEvents) {
        for index in 0..self.len() {
            let entry = self.get(index);
            entry.file.unregister(waker, entry.events);
        }
    }
}

fn poll_once(entries: &PollEntries, poll_fds: &mut [pollfd]) -> usize {
    let mut res = 0usize;
    for index in 0..entries.len() {
        let entry = entries.get(index);
        let mut result = entry.file.poll();
        if result.contains(IoEvents::IN) {
            result |= IoEvents::RDNORM;
        }
        if result.contains(IoEvents::OUT) {
            result |= IoEvents::WRNORM;
        }
        result &= entry.events;

        poll_fds[entry.index].revents = result.bits() as _;
        if result.bits() != 0 {
            res += 1;
        }
    }
    res
}

fn do_poll(
    poll_fds: &mut [pollfd],
    timeout: Option<TimeValue>,
    sigmask: Option<SignalSet>,
) -> AxResult<isize> {
    debug!("do_poll fds={poll_fds:?} timeout={timeout:?}");

    let mut nval = 0usize;
    let mut entries = PollEntries::new();
    for (index, fd) in poll_fds.iter_mut().enumerate() {
        if fd.fd < 0 {
            // Linux ignores negative descriptors and clears revents.
            fd.revents = 0;
            continue;
        }
        match get_file_like(fd.fd) {
            Ok(file) => {
                let events = IoEvents::from_bits(fd.events as _).ok_or(AxError::InvalidInput)?
                    | IoEvents::ALWAYS_POLL;
                entries.push(PollEntry {
                    file,
                    events,
                    index,
                });
            }
            Err(_) => {
                // If the fd is invalid, set revents to POLLNVAL
                fd.revents = POLLNVAL as _;
                nval += 1;
            }
        }
    }
    if nval > 0 {
        // Linux still reports ready valid descriptors alongside POLLNVAL, but
        // never blocks once any descriptor is invalid.
        let ready = poll_once(&entries, poll_fds);
        return Ok((nval + ready) as isize);
    }

    with_blocked_signals(sigmask, || {
        // Already-ready descriptors win over a pending signal, matching
        // Linux; only an otherwise blocking call reports EINTR.
        let ready = poll_once(&entries, poll_fds);
        if ready > 0 {
            return Ok(ready as isize);
        }
        if interrupted_now() {
            return Err(AxError::Interrupted);
        }
        if timeout == Some(Duration::ZERO) {
            return Ok(0);
        }

        match block_on(future::timeout(
            timeout,
            poll_io(&entries, IoEvents::empty(), false, || {
                let res = poll_once(&entries, poll_fds);
                if res > 0 {
                    Ok(res as isize)
                } else {
                    Err(AxError::WouldBlock)
                }
            }),
        )) {
            Ok(r) => r,
            Err(_) => Ok(0),
        }
    })
}

#[cfg(target_arch = "x86_64")]
pub fn sys_poll(fds: UserPtr<pollfd>, nfds: u32, timeout: i32) -> AxResult<isize> {
    let fds = fds.get_as_mut_slice(nfds as usize)?;
    let timeout = if timeout < 0 {
        None
    } else {
        Some(TimeValue::from_millis(timeout as u64))
    };
    do_poll(fds, timeout, None)
}

pub fn sys_ppoll(
    fds: UserPtr<pollfd>,
    nfds: i32,
    timeout: UserConstPtr<timespec>,
    sigmask: UserConstPtr<SignalSet>,
    sigsetsize: usize,
) -> AxResult<isize> {
    check_sigset_size(sigsetsize)?;
    let nfds = nfds.try_into().map_err(|_| AxError::InvalidInput)?;
    let mut empty = [];
    let fds = if nfds == 0 {
        // libc pause() uses ppoll(NULL, 0, NULL, NULL) on architectures without
        // a dedicated pause syscall, so a zero-length list may have a NULL ptr.
        &mut empty[..]
    } else {
        fds.get_as_mut_slice(nfds)?
    };
    let timeout = nullable!(timeout.get_as_ref())?
        .map(|ts| ts.try_into_time_value())
        .transpose()?;
    // TODO: handle signal
    do_poll(fds, timeout, nullable!(sigmask.get_as_ref())?.copied())
}
