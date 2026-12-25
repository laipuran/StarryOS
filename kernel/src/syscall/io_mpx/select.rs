use alloc::{sync::Arc, vec::Vec};
use core::{cell::Cell, fmt, ptr, task::Context, time::Duration};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, Pollable};
use axtask::future::{self, block_on, poll_io};
use linux_raw_sys::general::*;
use starry_signal::SignalSet;

use super::interrupted_now;
use crate::{
    file::{FileLike, current_fd_table, get_file_like},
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

    fn unregister(&self, waker: &core::task::Waker, _events: IoEvents) {
        for entry in &self.files {
            entry.file.unregister(waker, entry.events);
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

struct SelectSets {
    read: FdSet,
    write: FdSet,
    except: FdSet,
    word_len: usize,
    byte_len: usize,
}

fn clear_select_sets(sets: &mut SelectSets) {
    let word_len = sets.word_len;
    sets.read.0[..word_len].fill(0);
    sets.write.0[..word_len].fill(0);
    sets.except.0[..word_len].fill(0);
}

fn apply_select_masks(sets: &mut SelectSets, ready: IoEvents) -> usize {
    let in_mask = if ready.contains(IoEvents::IN) { !0 } else { 0 };
    let out_mask = if ready.contains(IoEvents::OUT) { !0 } else { 0 };
    let err_mask = if ready.contains(IoEvents::ERR) { !0 } else { 0 };
    let word_len = sets.word_len;
    let mut res = 0usize;
    for word in 0..word_len {
        let read = sets.read.0[word] & in_mask;
        let write = sets.write.0[word] & out_mask;
        let except = sets.except.0[word] & err_mask;
        sets.read.0[word] = read;
        sets.write.0[word] = write;
        sets.except.0[word] = except;
        res +=
            read.count_ones() as usize + write.count_ones() as usize + except.count_ones() as usize;
    }
    res
}

fn store_set(dst: Option<&mut __kernel_fd_set>, src: &FdSet, byte_len: usize) {
    if let Some(dst) = dst
        && byte_len > 0
    {
        // SAFETY: the user memory was validated and populated by `UserPtr::get_as_mut`.
        unsafe {
            ptr::copy_nonoverlapping(
                src.0.as_ptr() as *const u8,
                dst as *mut __kernel_fd_set as *mut u8,
                byte_len,
            );
        }
    }
}

fn store_outputs(
    readfds: &mut Option<&mut __kernel_fd_set>,
    writefds: &mut Option<&mut __kernel_fd_set>,
    exceptfds: &mut Option<&mut __kernel_fd_set>,
    sets: &SelectSets,
) {
    store_set(readfds.as_deref_mut(), &sets.read, sets.byte_len);
    store_set(writefds.as_deref_mut(), &sets.write, sets.byte_len);
    store_set(exceptfds.as_deref_mut(), &sets.except, sets.byte_len);
}

struct FastSelectInfo {
    file: Option<Arc<dyn FileLike>>,
    interest: IoEvents,
    has_read_bits: bool,
    has_write_bits: bool,
    has_except_bits: bool,
}

impl FastSelectInfo {
    fn is_ready(&self, ready: IoEvents) -> bool {
        (self.has_read_bits && ready.contains(IoEvents::IN))
            || (self.has_write_bits && ready.contains(IoEvents::OUT))
            || (self.has_except_bits && ready.contains(IoEvents::ERR))
    }
}

struct SingleFilePoll {
    file: Option<Arc<dyn FileLike>>,
    events: IoEvents,
}

impl Pollable for SingleFilePoll {
    fn poll(&self) -> IoEvents {
        unreachable!()
    }

    fn register(&self, context: &mut Context<'_>, _events: IoEvents) {
        if let Some(file) = &self.file {
            file.register(context, self.events);
        }
    }

    fn unregister(&self, waker: &core::task::Waker, _events: IoEvents) {
        if let Some(file) = &self.file {
            file.unregister(waker, self.events);
        }
    }
}

fn scan_fast_select(sets: &SelectSets) -> AxResult<Option<FastSelectInfo>> {
    let word_len = sets.word_len;
    let mut interest = IoEvents::empty();
    let mut has_read_bits = false;
    let mut has_write_bits = false;
    let mut has_except_bits = false;
    for word in 0..word_len {
        if sets.read.0[word] != 0 {
            has_read_bits = true;
            interest |= IoEvents::IN;
        }
        if sets.write.0[word] != 0 {
            has_write_bits = true;
            interest |= IoEvents::OUT;
        }
        if sets.except.0[word] != 0 {
            has_except_bits = true;
            interest |= IoEvents::ERR;
        }
    }
    if interest.is_empty() {
        return Ok(Some(FastSelectInfo {
            file: None,
            interest,
            has_read_bits,
            has_write_bits,
            has_except_bits,
        }));
    }

    let files = current_fd_table();
    let fd_table = files.read();
    let mut first: Option<&Arc<dyn FileLike>> = None;
    let mut multiple = false;
    for word in 0..word_len {
        let mut bits = sets.read.0[word] | sets.write.0[word] | sets.except.0[word];
        while bits != 0 {
            let bit = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let fd = (word << 6) + bit;
            let entry = fd_table.get(fd).ok_or(AxError::BadFileDescriptor)?;
            if !multiple {
                match first {
                    None => first = Some(&entry.inner),
                    Some(file) if Arc::ptr_eq(file, &entry.inner) => {}
                    Some(_) => multiple = true,
                }
            }
        }
    }
    if multiple {
        return Ok(None);
    }
    Ok(Some(FastSelectInfo {
        file: first.map(Arc::clone),
        interest,
        has_read_bits,
        has_write_bits,
        has_except_bits,
    }))
}

fn select_single_file(
    info: FastSelectInfo,
    sets: &mut SelectSets,
    mut readfds: Option<&mut __kernel_fd_set>,
    mut writefds: Option<&mut __kernel_fd_set>,
    mut exceptfds: Option<&mut __kernel_fd_set>,
    timeout: Option<Duration>,
    sigmask: Option<SignalSet>,
) -> AxResult<isize> {
    with_blocked_signals(sigmask, || {
        // Already-ready descriptors win over a pending signal, matching
        // Linux; only an otherwise blocking call reports EINTR.
        let ready = info
            .file
            .as_ref()
            .map_or(IoEvents::empty(), |file| file.poll());
        if info.is_ready(ready) {
            let res = apply_select_masks(sets, ready);
            store_outputs(&mut readfds, &mut writefds, &mut exceptfds, sets);
            return Ok(res as isize);
        }
        if interrupted_now() {
            return Err(AxError::Interrupted);
        }
        if timeout == Some(Duration::ZERO) {
            clear_select_sets(sets);
            store_outputs(&mut readfds, &mut writefds, &mut exceptfds, sets);
            return Ok(0);
        }

        let poller = SingleFilePoll {
            file: info.file.clone(),
            events: info.interest,
        };
        match block_on(future::timeout(
            timeout,
            poll_io(&poller, IoEvents::empty(), false, || {
                let ready = info
                    .file
                    .as_ref()
                    .map_or(IoEvents::empty(), |file| file.poll());
                if !info.is_ready(ready) {
                    return Err(AxError::WouldBlock);
                }
                let res = apply_select_masks(sets, ready);
                store_outputs(&mut readfds, &mut writefds, &mut exceptfds, sets);
                Ok(res as isize)
            }),
        )) {
            Ok(r) => r,
            Err(_) => {
                clear_select_sets(sets);
                store_outputs(&mut readfds, &mut writefds, &mut exceptfds, sets);
                Ok(0)
            }
        }
    })
}

/// Polls every selected fd once in ascending fd order, filling the output sets
/// directly without building `SelectPollSet` or its heap vectors. Returns the
/// total number of ready bits written and `EBADF` for the first missing fd.
fn poll_ready_fds(
    sets: &SelectSets,
    read_out: &mut FdSet,
    write_out: &mut FdSet,
    except_out: &mut FdSet,
) -> AxResult<usize> {
    let mut res = 0usize;
    for word in 0..sets.word_len {
        let mut bits = sets.read.0[word] | sets.write.0[word] | sets.except.0[word];
        while bits != 0 {
            let bit = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let fd = (word << 6) + bit;
            let mask = 1u64 << bit;
            let file = get_file_like(fd as i32)?;
            let ready = file.poll();
            if ready.contains(IoEvents::IN) && sets.read.0[word] & mask != 0 {
                read_out.0[word] |= mask;
                res += 1;
            }
            if ready.contains(IoEvents::OUT) && sets.write.0[word] & mask != 0 {
                write_out.0[word] |= mask;
                res += 1;
            }
            if ready.contains(IoEvents::ERR) && sets.except.0[word] & mask != 0 {
                except_out.0[word] |= mask;
                res += 1;
            }
        }
    }
    Ok(res)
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

    let word_len = (nfds as usize).div_ceil(64);
    let byte_len = (nfds as usize).div_ceil(8);
    let mut sets = SelectSets {
        read: FdSet::new(nfds as _, readfds.as_deref()),
        write: FdSet::new(nfds as _, writefds.as_deref()),
        except: FdSet::new(nfds as _, exceptfds.as_deref()),
        word_len,
        byte_len,
    };

    debug!(
        "sys_select <= nfds: {nfds} sets: [read: {:?}, write: {:?}, except: {:?}] timeout: \
         {timeout:?}",
        &sets.read, &sets.write, &sets.except
    );

    if let Some(info) = scan_fast_select(&sets)? {
        return select_single_file(
            info,
            &mut sets,
            readfds.as_deref_mut(),
            writefds.as_deref_mut(),
            exceptfds.as_deref_mut(),
            timeout,
            sigmask.copied(),
        );
    }

    with_blocked_signals(sigmask.copied(), || {
        // Multi-file calls are often already ready or use a zero timeout (for
        // example iperf's readiness polls). Check each fd once on the stack and
        // write the result directly before allocating a blocking poll set.
        // `scan_fast_select` already validated every selected fd before the
        // signal-mask/EBADF checks, matching Linux's EBADF priority.
        let mut ready_sets = SelectSets {
            read: FdSet([0u64; FD_WORDS]),
            write: FdSet([0u64; FD_WORDS]),
            except: FdSet([0u64; FD_WORDS]),
            word_len,
            byte_len,
        };
        let res = poll_ready_fds(
            &sets,
            &mut ready_sets.read,
            &mut ready_sets.write,
            &mut ready_sets.except,
        )?;
        if res > 0 {
            store_outputs(&mut readfds, &mut writefds, &mut exceptfds, &ready_sets);
            return Ok(res as isize);
        }
        if interrupted_now() {
            return Err(AxError::Interrupted);
        }
        if timeout == Some(Duration::ZERO) {
            store_outputs(&mut readfds, &mut writefds, &mut exceptfds, &ready_sets);
            return Ok(0);
        }

        let files = current_fd_table();
        let fd_table = files.read();
        let mut fd_count = 0usize;
        for word in 0..word_len {
            fd_count += (sets.read.0[word] | sets.write.0[word] | sets.except.0[word]).count_ones()
                as usize;
        }
        let mut poll_set = SelectPollSet {
            files: Vec::with_capacity(fd_count),
            fds: Vec::with_capacity(fd_count),
        };
        for word in 0..word_len {
            let mut bits = sets.read.0[word] | sets.write.0[word] | sets.except.0[word];
            while bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let fd = (word << 6) + bit;
                let mask = 1u64 << bit;
                let entry = fd_table.get(fd).ok_or(AxError::BadFileDescriptor)?;
                let mut events = 0u32;
                if sets.read.0[word] & mask != 0 {
                    events |= EV_IN;
                }
                if sets.write.0[word] & mask != 0 {
                    events |= EV_OUT;
                }
                if sets.except.0[word] & mask != 0 {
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
        clear_select_sets(&mut sets);

        match block_on(future::timeout(
            timeout,
            poll_io(&poll_set, IoEvents::empty(), false, || {
                let res = poll_select(&poll_set, &mut sets.read, &mut sets.write, &mut sets.except);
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
                    store_outputs(&mut readfds, &mut writefds, &mut exceptfds, &sets);
                }
                r
            }
            Err(_) => {
                store_outputs(&mut readfds, &mut writefds, &mut exceptfds, &sets);
                Ok(0)
            }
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
