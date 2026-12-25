use alloc::{borrow::Cow, format, sync::Arc};
use core::{
    mem,
    sync::atomic::{AtomicBool, Ordering},
    task::{Context, Waker},
};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, Pollable};
use axsync::Mutex;
use axtask::{
    current,
    future::{block_on, poll_io},
};
use linux_raw_sys::{
    general::{PIPE_BUF, POLL_IN, POLL_OUT, S_IFIFO},
    ioctl::FIONREAD,
};
use memory_addr::PAGE_SIZE_4K;
use ringbuf::{
    HeapRb,
    traits::{Consumer, Observer, Producer},
};
use starry_signal::{SignalInfo, Signo};
use starry_vm::VmMutPtr;

use super::{
    FileLike, Kstat,
    async_io::IoSignals,
    flock::{Flock, LockKey},
};
use crate::{
    file::{IoDst, IoSrc},
    task::{AsThread, send_signal_to_process},
};

const RING_BUFFER_INIT_SIZE: usize = 65536; // 64 KiB
const WAITER_SLOTS: usize = 64;

struct WaitInner {
    slots: [Option<Waker>; WAITER_SLOTS],
    evict: usize,
    len: usize,
}

/// Fixed-capacity wait set that does not allocate when registering or waking.
struct WaitSet(spin::Mutex<WaitInner>);

impl WaitSet {
    fn new() -> Self {
        Self(spin::Mutex::new(WaitInner {
            slots: [const { None }; WAITER_SLOTS],
            evict: 0,
            len: 0,
        }))
    }

    fn register(&self, waker: &Waker) {
        let displaced = {
            let mut inner = self.0.lock();
            let idx = if inner.len < WAITER_SLOTS {
                inner
                    .slots
                    .iter()
                    .position(Option::is_none)
                    .expect("free waiter slot")
            } else {
                let idx = inner.evict;
                inner.evict = (idx + 1) % WAITER_SLOTS;
                idx
            };
            let old = inner.slots[idx].replace(waker.clone());
            if old.is_none() {
                inner.len += 1;
            }
            old
        };
        if let Some(old) = displaced
            && !old.will_wake(waker)
        {
            old.wake();
        }
    }

    fn wake(&self) -> usize {
        // Snapshot the current waiters before waking them. Waking can run a
        // waiter immediately (preemption), and that waiter may register again
        // in this set; it must not be picked up by the same wake call. Swap in
        // a fresh fixed-size table without heap allocation in the critical
        // section so allocation failure cannot panic in wake/drop paths.
        let mut woken = 0;
        let old = {
            let mut inner = self.0.lock();
            if inner.len == 0 {
                return 0;
            }
            mem::replace(
                &mut *inner,
                WaitInner {
                    slots: [const { None }; WAITER_SLOTS],
                    evict: 0,
                    len: 0,
                },
            )
        };
        for waker in old.slots.into_iter().flatten() {
            woken += 1;
            waker.wake();
        }
        woken
    }
}

impl Drop for WaitSet {
    fn drop(&mut self) {
        self.wake();
    }
}

struct Shared {
    buffer: Mutex<HeapRb<u8>>,
    closed: AtomicBool,
    poll_rx: WaitSet,
    poll_tx: WaitSet,
    poll_close: WaitSet,
    reader: IoSignals,
    writer: IoSignals,
}

pub struct Pipe {
    pub(super) flock: Flock,
    pub(super) ofd_locks: super::locks::OfdLocks,
    read_side: bool,
    shared: Arc<Shared>,
    non_blocking: AtomicBool,
}
impl Drop for Pipe {
    fn drop(&mut self) {
        // Publish closure before waking the peer: shared is dropped after this method.
        self.signals().enable(None);
        self.shared.closed.store(true, Ordering::Release);
        self.shared.poll_close.wake();
        if self.read_side {
            self.shared.writer.notify(POLL_OUT, None);
        } else {
            self.shared.reader.notify(POLL_IN, None);
        }
    }
}

impl Pipe {
    pub fn new() -> (Pipe, Pipe) {
        let shared = Arc::new(Shared {
            buffer: Mutex::new(HeapRb::new(RING_BUFFER_INIT_SIZE)),
            closed: AtomicBool::new(false),
            poll_rx: WaitSet::new(),
            poll_tx: WaitSet::new(),
            poll_close: WaitSet::new(),
            reader: IoSignals::default(),
            writer: IoSignals::default(),
        });
        let read_end = Pipe {
            flock: Flock::default(),
            ofd_locks: Default::default(),
            read_side: true,
            shared: shared.clone(),
            non_blocking: AtomicBool::new(false),
        };
        let write_end = Pipe {
            flock: Flock::default(),
            ofd_locks: Default::default(),
            read_side: false,
            shared,
            non_blocking: AtomicBool::new(false),
        };
        (read_end, write_end)
    }

    pub(crate) fn signals(&self) -> &IoSignals {
        if self.read_side {
            &self.shared.reader
        } else {
            &self.shared.writer
        }
    }

    pub(super) fn lock_key(&self) -> LockKey {
        LockKey::Pipe(Arc::as_ptr(&self.shared).addr())
    }

    pub const fn is_read(&self) -> bool {
        self.read_side
    }

    pub const fn is_write(&self) -> bool {
        !self.read_side
    }

    pub fn closed(&self) -> bool {
        self.shared.closed.load(Ordering::Acquire)
    }

    pub fn capacity(&self) -> usize {
        self.shared.buffer.lock().capacity().get()
    }

    pub fn resize(&self, new_size: usize) -> AxResult<()> {
        let new_size = new_size.div_ceil(PAGE_SIZE_4K).max(1) * PAGE_SIZE_4K;

        let mut buffer = self.shared.buffer.lock();
        if new_size == buffer.capacity().get() {
            return Ok(());
        }
        if new_size < buffer.occupied_len() {
            return Err(AxError::ResourceBusy);
        }
        let old_buffer = mem::replace(&mut *buffer, HeapRb::new(new_size));
        let (left, right) = old_buffer.as_slices();
        buffer.push_slice(left);
        buffer.push_slice(right);
        drop(buffer);
        self.shared.poll_tx.wake();
        Ok(())
    }
}

fn raise_pipe() {
    let curr = current();
    send_signal_to_process(
        curr.as_thread().proc_data.proc.pid(),
        Some(SignalInfo::new_kernel(Signo::SIGPIPE)),
    )
    .expect("Failed to send SIGPIPE");
}

impl Pipe {
    fn try_read(&self, dst: &mut IoDst) -> AxResult<usize> {
        let cons = self.shared.buffer.lock();
        let (left, right) = cons.as_slices();
        let mut count = dst.write(left)?;
        if count >= left.len() {
            count += dst.write(right)?;
        }
        // Check closure under the buffer lock so a writer cannot enqueue
        // its last bytes and close between the empty read and the EOF check.
        if count == 0 {
            return if self.closed() {
                Ok(0)
            } else {
                Err(AxError::WouldBlock)
            };
        }
        unsafe { cons.advance_read_index(count) };
        drop(cons);
        self.shared.poll_tx.wake();
        self.shared.writer.notify(POLL_OUT, None);
        Ok(count)
    }

    fn try_write(&self, src: &mut IoSrc, size: usize, atomic: bool) -> AxResult<usize> {
        if self.closed() {
            raise_pipe();
            return Err(AxError::BrokenPipe);
        }
        let written = {
            let mut prod = self.shared.buffer.lock();
            let available = prod.vacant_len();
            if available == 0 || (atomic && available < size) {
                0
            } else {
                let (left, right) = prod.vacant_slices_mut();
                let mut count = src.read(unsafe { left.assume_init_mut() })?;
                if count >= left.len() {
                    count += src.read(unsafe { right.assume_init_mut() })?;
                }
                unsafe { prod.advance_write_index(count) };
                count
            }
        };
        if written > 0 {
            self.shared.poll_rx.wake();
            self.shared.reader.notify(POLL_IN, None);
        }
        Ok(written)
    }
}

impl FileLike for Pipe {
    fn read(&self, dst: &mut IoDst) -> AxResult<usize> {
        if !self.is_read() {
            return Err(AxError::BadFileDescriptor);
        }
        if dst.is_full() {
            return Ok(0);
        }

        // Fast path: data or EOF is already available; skip the block_on future
        // and its per-call waker allocation.
        match self.try_read(dst) {
            Ok(count) => return Ok(count),
            Err(AxError::WouldBlock) => {}
            Err(err) => return Err(err),
        }
        if self.nonblocking() {
            return Err(AxError::WouldBlock);
        }

        // Optimistically let a runnable peer produce data before building the
        // full blocking wait state; fall back to sleeping if it is not ready.
        axtask::yield_now();
        match self.try_read(dst) {
            Ok(count) => return Ok(count),
            Err(AxError::WouldBlock) => {}
            Err(err) => return Err(err),
        }

        block_on(poll_io(self, IoEvents::IN, false, || self.try_read(dst)))
    }

    fn write(&self, src: &mut IoSrc) -> AxResult<usize> {
        if !self.is_write() {
            return Err(AxError::BadFileDescriptor);
        }
        let size = src.remaining();
        if size == 0 {
            return Ok(0);
        }

        let atomic = size <= PIPE_BUF as usize;

        // Fast path: space is already available; skip the block_on future and
        // its per-call waker allocation.
        let written = self.try_write(src, size, atomic)?;
        if written == size {
            return Ok(written);
        }
        if self.nonblocking() {
            return if written > 0 {
                Ok(written)
            } else {
                Err(AxError::WouldBlock)
            };
        }

        let mut total_written = written;
        // Optimistically give a runnable reader a chance to free space before
        // building the full blocking wait state.
        axtask::yield_now();
        match self.try_write(src, size, atomic) {
            Ok(0) => {}
            Ok(count) => {
                total_written += count;
                if total_written == size || self.nonblocking() {
                    return Ok(total_written);
                }
            }
            Err(err) => return Err(err),
        }
        block_on(poll_io(self, IoEvents::OUT, false, || {
            match self.try_write(src, size, atomic) {
                Ok(0) => Err(AxError::WouldBlock),
                Ok(count) => {
                    total_written += count;
                    if total_written == size || self.nonblocking() {
                        Ok(())
                    } else {
                        Err(AxError::WouldBlock)
                    }
                }
                Err(err) => Err(err),
            }
        }))?;
        Ok(total_written)
    }

    fn stat(&self) -> AxResult<Kstat> {
        Ok(Kstat {
            mode: S_IFIFO | if self.is_read() { 0o444 } else { 0o222 },
            ..Default::default()
        })
    }

    fn path(&self) -> Cow<'_, str> {
        format!("pipe:[{}]", self as *const _ as usize).into()
    }

    fn set_nonblocking(&self, nonblocking: bool) -> AxResult {
        self.non_blocking.store(nonblocking, Ordering::Release);
        Ok(())
    }

    fn nonblocking(&self) -> bool {
        self.non_blocking.load(Ordering::Acquire)
    }

    fn ioctl(&self, cmd: u32, arg: usize) -> AxResult<usize> {
        match cmd {
            FIONREAD => {
                (arg as *mut u32).vm_write(self.shared.buffer.lock().occupied_len() as u32)?;
                Ok(0)
            }
            _ => Err(AxError::NotATty),
        }
    }
}

impl Pollable for Pipe {
    fn poll(&self) -> IoEvents {
        let mut events = IoEvents::empty();
        let buf = self.shared.buffer.lock();
        if self.read_side {
            events.set(IoEvents::IN, buf.occupied_len() > 0);
            events.set(IoEvents::HUP, self.closed());
        } else {
            events.set(IoEvents::OUT, buf.vacant_len() >= PIPE_BUF as usize);
        }
        events
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        if events.contains(IoEvents::IN) {
            self.shared.poll_rx.register(context.waker());
        }
        if events.contains(IoEvents::OUT) {
            self.shared.poll_tx.register(context.waker());
        }
        self.shared.poll_close.register(context.waker());
    }
}
