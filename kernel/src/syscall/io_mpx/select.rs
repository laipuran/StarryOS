use alloc::{sync::Arc, vec::Vec};
use core::{
    cell::Cell,
    fmt, ptr,
    task::{Context, Waker},
    time::Duration,
};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, Pollable};
use axtask::{
    current,
    future::{self, block_on, poll_io},
};
use linux_raw_sys::{general::*, select_macros::FD_ZERO};
use starry_signal::SignalSet;

use crate::{
    file::{FileLike, current_fd_table},
    mm::{UserConstPtr, UserPtr, nullable},
    syscall::signal::check_sigset_size,
    task::with_blocked_signals,
    time::TimeValueLike,
};

const FD_WORDS: usize = __FD_SETSIZE as usize / 64;
const PACK_FD_MASK: u32 = 0x3ff;
const PACK_FILE_SHIFT: u32 = 10;
const PACK_EVENTS_SHIFT: u32 = 20;
const EV_IN: u32 = IoEvents::IN.bits();
const EV_OUT: u32 = IoEvents::OUT.bits();
const EV_ERR: u32 = IoEvents::ERR.bits();

#[derive(Clone, Copy)]
struct FdSet([u64; FD_WORDS]);

impl FdSet {
    fn new(nfds: usize, fds: Option<&__kernel_fd_set>) -> Self {
        let mut words = [0u64; FD_WORDS];
        if let Some(fds) = fds {
            let byte_len = nfds.div_ceil(8);
            // SAFETY: the user memory was validated and populated by `UserPtr::get_as_mut`.
            unsafe {
                ptr::copy_nonoverlapping(
                    fds as *const __kernel_fd_set as *const u8,
                    words.as_mut_ptr() as *mut u8,
                    byte_len,
                );
            }
        }
        let rem = nfds % 64;
        if rem != 0 {
            words[nfds / 64] &= (1u64 << rem) - 1;
        }
        Self(words)
    }

    fn clear(&mut self) {
        self.0 = [0; FD_WORDS];
    }
}

impl fmt::Debug for FdSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_list();
        for (word_idx, word) in self.0.iter().enumerate() {
            let mut bits = *word;
            while bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                list.entry(&(word_idx * 64 + bit));
            }
        }
        list.finish()
    }
}

struct SelectFile {
    file: Arc<dyn FileLike>,
    events: IoEvents,
    ready: Cell<IoEvents>,
}

struct SelectPollSet {
    files: Vec<SelectFile>,
    fds: Vec<u32>,
}

impl Pollable for SelectPollSet {
    fn poll(&self) -> IoEvents {
        unreachable!()
    }

    fn register(&self, context: &mut Context<'_>, _events: IoEvents) {
        for entry in &self.files {
            entry.file.register(context, entry.events);
        }
    }
}

fn poll_select(
    poll_set: &SelectPollSet,
    read_out: &mut FdSet,
    write_out: &mut FdSet,
    except_out: &mut FdSet,
) -> usize {
    for entry in &poll_set.files {
        entry.ready.set(entry.file.poll());
    }

    let mut res = 0usize;
    for &packed in &poll_set.fds {
        let fd = (packed & PACK_FD_MASK) as usize;
        let file = ((packed >> PACK_FILE_SHIFT) & PACK_FD_MASK) as usize;
        let interest = packed >> PACK_EVENTS_SHIFT;
        let events = poll_set.files[file].ready.get().bits() & interest;
        if events == 0 {
            continue;
        }
        let word = fd >> 6;
        let bit = 1u64 << (fd & 63);
        if events & EV_IN != 0 {
            res += 1;
            read_out.0[word] |= bit;
        }
        if events & EV_OUT != 0 {
            res += 1;
            write_out.0[word] |= bit;
        }
        if events & EV_ERR != 0 {
            res += 1;
            except_out.0[word] |= bit;
        }
    }
    res
}

fn store_set(dst: Option<&mut __kernel_fd_set>, src: &FdSet) {
    if let Some(dst) = dst {
        // SAFETY: the user memory was validated and populated by `UserPtr::get_as_mut`.
        unsafe {
            ptr::copy_nonoverlapping(
                src.0.as_ptr() as *const u8,
                dst as *mut __kernel_fd_set as *mut u8,
                size_of::<__kernel_fd_set>(),
            );
        }
    }
}

fn do_select(
    nfds: u32,
    readfds: UserPtr<__kernel_fd_set>,
    writefds: UserPtr<__kernel_fd_set>,
    exceptfds: UserPtr<__kernel_fd_set>,
    timeout: Option<Duration>,
    sigmask: UserConstPtr<SignalSetWithSize>,
) -> AxResult<isize> {
    if nfds > __FD_SETSIZE {
        return Err(AxError::InvalidInput);
    }
    let sigmask = if let Some(sigmask) = nullable!(sigmask.get_as_ref())? {
        check_sigset_size(sigmask.sigsetsize)?;
        let set = sigmask.set;
        nullable!(set.get_as_ref())?
    } else {
        None
    };

    let mut readfds = nullable!(readfds.get_as_mut())?;
    let mut writefds = nullable!(writefds.get_as_mut())?;
    let mut exceptfds = nullable!(exceptfds.get_as_mut())?;

    let has_read = readfds.is_some();
    let has_write = writefds.is_some();
    let has_except = exceptfds.is_some();
    let mut read_set = FdSet::new(nfds as _, readfds.as_deref());
    let mut write_set = FdSet::new(nfds as _, writefds.as_deref());
    let mut except_set = FdSet::new(nfds as _, exceptfds.as_deref());

    debug!(
        "sys_select <= nfds: {nfds} sets: [read: {read_set:?}, write: {write_set:?}, except: \
         {except_set:?}] timeout: {timeout:?}"
    );

    let files = current_fd_table();
    let fd_table = files.read();
    let word_len = (nfds as usize).div_ceil(64);
    let mut fd_count = 0usize;
    for word in 0..word_len {
        fd_count +=
            (read_set.0[word] | write_set.0[word] | except_set.0[word]).count_ones() as usize;
    }
    let mut poll_set = SelectPollSet {
        files: Vec::with_capacity(fd_count),
        fds: Vec::with_capacity(fd_count),
    };
    for word in 0..word_len {
        let mut bits = read_set.0[word] | write_set.0[word] | except_set.0[word];
        while bits != 0 {
            let bit = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let fd = (word << 6) + bit;
            let mask = 1u64 << bit;
            let entry = fd_table.get(fd).ok_or(AxError::BadFileDescriptor)?;
            let mut events = 0u32;
            if read_set.0[word] & mask != 0 {
                events |= EV_IN;
            }
            if write_set.0[word] & mask != 0 {
                events |= EV_OUT;
            }
            if except_set.0[word] & mask != 0 {
                events |= EV_ERR;
            }
            let file_index = match poll_set.files.last_mut() {
                Some(last) if Arc::ptr_eq(&last.file, &entry.inner) => {
                    last.events |= IoEvents::from_bits_truncate(events);
                    poll_set.files.len() - 1
                }
                _ => {
                    poll_set.files.push(SelectFile {
                        file: entry.inner.clone(),
                        events: IoEvents::from_bits_truncate(events),
                        ready: Cell::new(IoEvents::empty()),
                    });
                    poll_set.files.len() - 1
                }
            };
            poll_set.fds.push(
                fd as u32
                    | ((file_index as u32) << PACK_FILE_SHIFT)
                    | (events << PACK_EVENTS_SHIFT),
            );
        }
    }

    drop(fd_table);
    read_set.clear();
    write_set.clear();
    except_set.clear();

    if let Some(readfds) = readfds.as_deref_mut() {
        unsafe { FD_ZERO(readfds) };
    }
    if let Some(writefds) = writefds.as_deref_mut() {
        unsafe { FD_ZERO(writefds) };
    }
    if let Some(exceptfds) = exceptfds.as_deref_mut() {
        unsafe { FD_ZERO(exceptfds) };
    }
    with_blocked_signals(sigmask.copied(), || {
        // Keep the interruptible-syscall check that the async path performed
        // before polling its first attempt.
        let mut noop_cx = Context::from_waker(Waker::noop());
        if current().poll_interrupt(&mut noop_cx).is_ready() {
            return Err(AxError::Interrupted);
        }

        let res = poll_select(&poll_set, &mut read_set, &mut write_set, &mut except_set);
        if res > 0 {
            if has_read {
                store_set(readfds.as_deref_mut(), &read_set);
            }
            if has_write {
                store_set(writefds.as_deref_mut(), &write_set);
            }
            if has_except {
                store_set(exceptfds.as_deref_mut(), &except_set);
            }
            return Ok(res as isize);
        }
        if timeout == Some(Duration::ZERO) {
            return Ok(0);
        }

        match block_on(future::timeout(
            timeout,
            poll_io(&poll_set, IoEvents::empty(), false, || {
                let res = poll_select(&poll_set, &mut read_set, &mut write_set, &mut except_set);
                if res > 0 {
                    Ok(res as isize)
                } else {
                    Err(AxError::WouldBlock)
                }
            }),
        )) {
            Ok(r) => {
                if let Ok(n) = r
                    && n > 0
                {
                    if has_read {
                        store_set(readfds.as_deref_mut(), &read_set);
                    }
                    if has_write {
                        store_set(writefds.as_deref_mut(), &write_set);
                    }
                    if has_except {
                        store_set(exceptfds.as_deref_mut(), &except_set);
                    }
                }
                r
            }
            Err(_) => Ok(0),
        }
    })
}

#[cfg(target_arch = "x86_64")]
pub fn sys_select(
    nfds: u32,
    readfds: UserPtr<__kernel_fd_set>,
    writefds: UserPtr<__kernel_fd_set>,
    exceptfds: UserPtr<__kernel_fd_set>,
    timeout: UserConstPtr<timeval>,
) -> AxResult<isize> {
    do_select(
        nfds,
        readfds,
        writefds,
        exceptfds,
        nullable!(timeout.get_as_ref())?
            .map(|it| it.try_into_time_value())
            .transpose()?,
        0.into(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSetWithSize {
    set: UserConstPtr<SignalSet>,
    sigsetsize: usize,
}

pub fn sys_pselect6(
    nfds: u32,
    readfds: UserPtr<__kernel_fd_set>,
    writefds: UserPtr<__kernel_fd_set>,
    exceptfds: UserPtr<__kernel_fd_set>,
    timeout: UserConstPtr<timespec>,
    sigmask: UserConstPtr<SignalSetWithSize>,
) -> AxResult<isize> {
    do_select(
        nfds,
        readfds,
        writefds,
        exceptfds,
        nullable!(timeout.get_as_ref())?
            .map(|ts| ts.try_into_time_value())
            .transpose()?,
        sigmask,
    )
}
