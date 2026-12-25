use alloc::{sync::Arc, vec::Vec};
use core::{
    cell::Cell,
    fmt,
    mem::MaybeUninit,
    ptr, slice,
    task::{Context, Waker},
    time::Duration,
};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, Pollable};
use axtask::future::{self, block_on, poll_io};
use linux_raw_sys::general::*;
use starry_signal::SignalSet;
use starry_vm::{vm_read_slice, vm_write_slice};

use super::interrupted_now;
use crate::{
    file::{FileLike, get_file_like},
    syscall::signal::check_sigset_size,
    task::{Thread, with_blocked_signals},
    time::TimeValueLike,
};

const FD_WORDS: usize = __FD_SETSIZE as usize / 64;
const FD_BYTES: usize = FD_WORDS * 8;
const PACK_FD_MASK: u32 = 0x3ff;
const PACK_FILE_SHIFT: u32 = 10;
const PACK_EVENTS_SHIFT: u32 = 20;
const EV_IN: u32 = IoEvents::IN.bits();
const EV_OUT: u32 = IoEvents::OUT.bits();
const EV_ERR: u32 = IoEvents::ERR.bits();

#[derive(Clone, Copy)]
struct FdSet([u64; FD_WORDS]);

#[inline(always)]
fn read_user<T>(ptr: *const T) -> AxResult<T> {
    let mut value = MaybeUninit::<T>::uninit();
    vm_read_slice(ptr, slice::from_mut(&mut value))?;
    // SAFETY: `vm_read_slice` initialized `value` on success.
    Ok(unsafe { value.assume_init() })
}

fn load_fd_set(nfds: usize, ptr: *mut __kernel_fd_set) -> AxResult<FdSet> {
    let mut words = [0u64; FD_WORDS];
    if !ptr.is_null() {
        let byte_len = nfds.div_ceil(8);
        if byte_len > 0 {
            let mut raw = [MaybeUninit::<u8>::uninit(); FD_BYTES];
            vm_read_slice(ptr.cast::<u8>(), &mut raw[..byte_len])?;
            // SAFETY: the first `byte_len` bytes of `raw` were initialized and
            // `words` has `FD_BYTES` bytes of storage.
            unsafe {
                ptr::copy_nonoverlapping(
                    raw.as_ptr().cast::<u8>(),
                    words.as_mut_ptr().cast::<u8>(),
                    byte_len,
                );
            }
        }
    }
    let rem = nfds % 64;
    if rem != 0 {
        words[nfds / 64] &= (1u64 << rem) - 1;
    }
    Ok(FdSet(words))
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

    fn unregister(&self, waker: &Waker, _events: IoEvents) {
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

fn store_set(dst: *mut __kernel_fd_set, src: &FdSet, byte_len: usize) -> AxResult<()> {
    if !dst.is_null() && byte_len > 0 {
        // SAFETY: `src` has `FD_BYTES` initialized bytes.
        let bytes = unsafe { slice::from_raw_parts(src.0.as_ptr().cast::<u8>(), byte_len) };
        vm_write_slice(dst.cast::<u8>(), bytes)?;
    }
    Ok(())
}

fn store_outputs(
    readfds: *mut __kernel_fd_set,
    writefds: *mut __kernel_fd_set,
    exceptfds: *mut __kernel_fd_set,
    sets: &SelectSets,
) -> AxResult<()> {
    store_set(readfds, &sets.read, sets.byte_len)?;
    store_set(writefds, &sets.write, sets.byte_len)?;
    store_set(exceptfds, &sets.except, sets.byte_len)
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

    fn unregister(&self, waker: &Waker, _events: IoEvents) {
        if let Some(file) = &self.file {
            file.unregister(waker, self.events);
        }
    }
}

fn scan_fast_select(thr: &Thread, sets: &SelectSets) -> AxResult<Option<FastSelectInfo>> {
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

    let Some(result) = thr.with_current_fd_table(|files| -> AxResult<Option<FastSelectInfo>> {
        let fd_table = files.read();
        let mut first: Option<&Arc<dyn FileLike>> = None;
        for word in 0..word_len {
            let mut bits = sets.read.0[word] | sets.write.0[word] | sets.except.0[word];
            while bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let fd = (word << 6) + bit;
                let entry = fd_table.get(fd).ok_or(AxError::BadFileDescriptor)?;
                match first {
                    None => first = Some(&entry.inner),
                    Some(file)
                        if Arc::as_ptr(file) as *const ()
                            == Arc::as_ptr(&entry.inner) as *const () => {}
                    Some(_) => return Ok(None),
                }
            }
        }
        Ok(Some(FastSelectInfo {
            file: first.map(Arc::clone),
            interest,
            has_read_bits,
            has_write_bits,
            has_except_bits,
        }))
    }) else {
        return Err(AxError::BadFileDescriptor);
    };
    result
}

#[allow(clippy::too_many_arguments)]
fn select_single_file(
    _thr: &Thread,
    info: FastSelectInfo,
    sets: &mut SelectSets,
    readfds: *mut __kernel_fd_set,
    writefds: *mut __kernel_fd_set,
    exceptfds: *mut __kernel_fd_set,
    timeout: Option<Duration>,
    sigmask: Option<SignalSet>,
) -> AxResult<isize> {
    let mut run = || -> AxResult<isize> {
        let ready = info
            .file
            .as_ref()
            .map_or(IoEvents::empty(), |file| file.poll());
        if info.is_ready(ready) {
            let res = apply_select_masks(sets, ready);
            store_outputs(readfds, writefds, exceptfds, sets)?;
            return Ok(res as isize);
        }
        if interrupted_now() {
            return Err(AxError::Interrupted);
        }
        if timeout == Some(Duration::ZERO) {
            clear_select_sets(sets);
            store_outputs(readfds, writefds, exceptfds, sets)?;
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
                store_outputs(readfds, writefds, exceptfds, sets)?;
                Ok(res as isize)
            }),
        )) {
            Ok(r) => r,
            Err(_) => {
                clear_select_sets(sets);
                store_outputs(readfds, writefds, exceptfds, sets)?;
                Ok(0)
            }
        }
    };
    if sigmask.is_some() {
        with_blocked_signals(sigmask, run)
    } else {
        run()
    }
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
    thr: &Thread,
    nfds: u32,
    readfds: *mut __kernel_fd_set,
    writefds: *mut __kernel_fd_set,
    exceptfds: *mut __kernel_fd_set,
    timeout: Option<Duration>,
    sigmask: *const SignalSetWithSize,
) -> AxResult<isize> {
    if nfds > __FD_SETSIZE {
        return Err(AxError::InvalidInput);
    }
    let sigmask = if sigmask.is_null() {
        None
    } else {
        let sigmask = read_user(sigmask)?;
        check_sigset_size(sigmask.sigsetsize)?;
        let set = sigmask.set;
        if set.is_null() {
            None
        } else {
            Some(read_user(set)?)
        }
    };

    let word_len = (nfds as usize).div_ceil(64);
    let byte_len = (nfds as usize).div_ceil(8);
    let mut sets = SelectSets {
        read: load_fd_set(nfds as usize, readfds)?,
        write: load_fd_set(nfds as usize, writefds)?,
        except: load_fd_set(nfds as usize, exceptfds)?,
        word_len,
        byte_len,
    };

    #[cfg(debug_assertions)]
    debug!(
        "sys_select <= nfds: {nfds} sets: [read: {:?}, write: {:?}, except: {:?}] timeout: \
         {timeout:?}",
        &sets.read, &sets.write, &sets.except
    );

    if let Some(info) = scan_fast_select(thr, &sets)? {
        return select_single_file(
            thr, info, &mut sets, readfds, writefds, exceptfds, timeout, sigmask,
        );
    }

    with_blocked_signals(sigmask, || {
        // Multi-file calls are often already ready or use a zero timeout (for
        // example iperf readiness polls). Check each fd once on the stack and
        // write the result directly before allocating a blocking poll set.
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
            store_outputs(readfds, writefds, exceptfds, &ready_sets)?;
            return Ok(res as isize);
        }
        if interrupted_now() {
            return Err(AxError::Interrupted);
        }
        if timeout == Some(Duration::ZERO) {
            store_outputs(readfds, writefds, exceptfds, &ready_sets)?;
            return Ok(0);
        }

        let mut fd_count = 0usize;
        for word in 0..word_len {
            fd_count += (sets.read.0[word] | sets.write.0[word] | sets.except.0[word]).count_ones()
                as usize;
        }
        let Some(poll_set) = thr.with_current_fd_table(|files| -> AxResult<SelectPollSet> {
            let fd_table = files.read();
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
            Ok(poll_set)
        }) else {
            return Err(AxError::BadFileDescriptor);
        };
        let poll_set = poll_set?;
        clear_select_sets(&mut sets);

        let res = poll_select(&poll_set, &mut sets.read, &mut sets.write, &mut sets.except);
        if res > 0 {
            store_outputs(readfds, writefds, exceptfds, &sets)?;
            return Ok(res as isize);
        }
        if interrupted_now() {
            return Err(AxError::Interrupted);
        }
        if timeout == Some(Duration::ZERO) {
            store_outputs(readfds, writefds, exceptfds, &sets)?;
            return Ok(0);
        }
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
            Ok(Ok(n)) => {
                if n > 0 {
                    store_outputs(readfds, writefds, exceptfds, &sets)?;
                }
                Ok(n)
            }
            Ok(Err(err)) => Err(err),
            Err(_) => {
                store_outputs(readfds, writefds, exceptfds, &sets)?;
                Ok(0)
            }
        }
    })
}

#[cfg(target_arch = "x86_64")]
pub fn sys_select(
    thr: &Thread,
    nfds: u32,
    readfds: *mut __kernel_fd_set,
    writefds: *mut __kernel_fd_set,
    exceptfds: *mut __kernel_fd_set,
    timeout: *const timeval,
) -> AxResult<isize> {
    let timeout = if timeout.is_null() {
        None
    } else {
        Some(read_user(timeout)?.try_into_time_value()?)
    };
    do_select(
        thr,
        nfds,
        readfds,
        writefds,
        exceptfds,
        timeout,
        ptr::null(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalSetWithSize {
    set: *const SignalSet,
    sigsetsize: usize,
}

pub fn sys_pselect6(
    thr: &Thread,
    nfds: u32,
    readfds: *mut __kernel_fd_set,
    writefds: *mut __kernel_fd_set,
    exceptfds: *mut __kernel_fd_set,
    timeout: *const timespec,
    sigmask: *const SignalSetWithSize,
) -> AxResult<isize> {
    let timeout = if timeout.is_null() {
        None
    } else {
        Some(read_user(timeout)?.try_into_time_value()?)
    };
    do_select(thr, nfds, readfds, writefds, exceptfds, timeout, sigmask)
}
