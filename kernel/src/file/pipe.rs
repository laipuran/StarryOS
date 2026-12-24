use alloc::{borrow::Cow, format, sync::Arc, vec, vec::Vec};
use core::{
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    task::{Context, Waker},
};

use axerrno::{AxError, AxResult};
use axio::{IoBuf, IoBufMut};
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
struct WaitSet(spin::Mutex<WaitInner>, AtomicUsize);

impl WaitSet {
    fn new() -> Self {
        Self(
            spin::Mutex::new(WaitInner {
                slots: [const { None }; WAITER_SLOTS],
                evict: 0,
                len: 0,
            }),
            AtomicUsize::new(0),
        )
    }

    fn register(&self, waker: &Waker) {
        let (displaced, len) = {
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
            (old, inner.len)
        };
        self.1.store(len, Ordering::Release);
        if let Some(old) = displaced
            && !old.will_wake(waker)
        {
            old.wake();
        }
    }

    fn wake(&self) -> usize {
        // A read or write with no registered waiters is the common case; avoid
        // the spin lock (and its atomic barrier) until a waiter exists.
        if self.1.load(Ordering::Acquire) == 0 {
            return 0;
        }
        let mut woken = 0;
        loop {
            let waker = {
                let mut inner = self.0.lock();
                if inner.len == 0 {
                    return woken;
                }
                let mut found = None;
                for slot in inner.slots.iter_mut() {
                    if let Some(waker) = slot.take() {
                        found = Some(waker);
                        break;
                    }
                }
                let Some(waker) = found else {
                    return woken;
                };
                inner.len -= 1;
                self.1.store(inner.len, Ordering::Release);
                waker
            };
            waker.wake();
            woken += 1;
        }
    }
}

impl Drop for WaitSet {
    fn drop(&mut self) {
        self.wake();
    }
}

struct PipeBuffer {
    data: Vec<u8>,
    head: usize,
    tail: usize,
    len: usize,
}

impl PipeBuffer {
    fn new(capacity: usize) -> Self {
        Self {
            data: vec![0; capacity],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    fn capacity(&self) -> usize {
        self.data.len()
    }

    fn occupied_len(&self) -> usize {
        self.len
    }

    fn vacant_len(&self) -> usize {
        self.data.len() - self.len
    }

    /// Returns the occupied bytes, contiguous first then wrapped.
    fn as_slices(&self) -> (&[u8], &[u8]) {
        if self.len == 0 {
            return (&[], &[]);
        }
        if self.head < self.tail {
            (&self.data[self.head..self.tail], &[])
        } else {
            (&self.data[self.head..], &self.data[..self.tail])
        }
    }

    /// Returns the vacant region, contiguous first then wrapped.
    fn vacant_slices_mut(&mut self) -> (&mut [u8], &mut [u8]) {
        let cap = self.data.len();
        let vacant = cap - self.len;
        if vacant == 0 {
            return (&mut [], &mut []);
        }
        let tail = self.tail;
        let first = (cap - tail).min(vacant);
        if first == vacant {
            (&mut self.data[tail..tail + first], &mut [])
        } else {
            let (low, high) = self.data.split_at_mut(tail);
            (high, &mut low[..vacant - first])
        }
    }

    fn advance_read_index(&mut self, count: usize) {
        debug_assert!(count <= self.len);
        let cap = self.data.len();
        self.head += count;
        if self.head >= cap {
            self.head -= cap;
        }
        self.len -= count;
        if self.len == 0 {
            self.head = 0;
            self.tail = 0;
        }
    }

    fn advance_write_index(&mut self, count: usize) {
        debug_assert!(self.len + count <= self.data.len());
        let cap = self.data.len();
        self.tail += count;
        if self.tail >= cap {
            self.tail -= cap;
        }
        self.len += count;
    }

    fn replace(&mut self, new_size: usize) {
        let len = self.len;
        let mut data = vec![0; new_size];
        let (left, right) = self.as_slices();
        if !left.is_empty() {
            data[..left.len()].copy_from_slice(left);
        }
        if !right.is_empty() {
            data[left.len()..len].copy_from_slice(right);
        }
        self.data = data;
        self.head = 0;
        self.tail = if len == new_size { 0 } else { len };
        self.len = len;
    }
}

struct Shared {
    buffer: Mutex<PipeBuffer>,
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
            buffer: Mutex::new(PipeBuffer::new(RING_BUFFER_INIT_SIZE)),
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
        self.shared.buffer.lock().capacity()
    }

    pub fn resize(&self, new_size: usize) -> AxResult<()> {
        let new_size = new_size.div_ceil(PAGE_SIZE_4K).max(1) * PAGE_SIZE_4K;

        let mut buffer = self.shared.buffer.lock();
        if new_size == buffer.capacity() {
            return Ok(());
        }
        if new_size < buffer.occupied_len() {
            return Err(AxError::ResourceBusy);
        }
        buffer.replace(new_size);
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
        let mut buf = self.shared.buffer.lock();
        // Check closure under the buffer lock so a writer cannot enqueue
        // its last bytes and close between the empty read and the EOF check.
        if buf.occupied_len() == 0 {
            let closed = self.closed();
            drop(buf);
            return if closed {
                Ok(0)
            } else {
                Err(AxError::WouldBlock)
            };
        }
        let (left, right) = buf.as_slices();
        let left_len = left.len();
        let mut count = 0;
        if left_len != 0 && dst.remaining_mut() != 0 {
            count = dst.write(left)?;
        }
        if count == left_len && !right.is_empty() && dst.remaining_mut() != 0 {
            count += dst.write(right)?;
        }
        if count == 0 {
            let closed = self.closed();
            drop(buf);
            return if closed {
                Ok(0)
            } else {
                Err(AxError::WouldBlock)
            };
        }
        buf.advance_read_index(count);
        drop(buf);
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
            let mut buf = self.shared.buffer.lock();
            let available = buf.vacant_len();
            if available == 0 || (atomic && available < size) {
                0
            } else {
                let (left, right) = buf.vacant_slices_mut();
                let left_len = left.len();
                let mut count = 0;
                if left_len != 0 && src.remaining() != 0 {
                    count = src.read(left)?;
                }
                if count == left_len && !right.is_empty() && src.remaining() != 0 {
                    count += src.read(right)?;
                }
                if count != 0 {
                    buf.advance_write_index(count);
                }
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
