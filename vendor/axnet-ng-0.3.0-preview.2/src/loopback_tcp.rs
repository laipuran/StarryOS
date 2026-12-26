//! Direct in-kernel loopback stream transport for connected IPv4/TCP sockets.
//!
//! Once a loopback connection reaches ESTABLISHED, both endpoints exchange
//! payload bytes through a pair of bounded rings instead of round-tripping
//! every segment through smoltcp serialization, router queues and the receive
//! parser. Connection setup, options and port ownership remain in smoltcp.

use alloc::{sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering};

use axerrno::{AxError, AxResult};
use axio::prelude::*;
use axhal::mem::{PhysAddr, phys_to_virt};
use axpoll::PollSet;
use axsync::{Mutex, spin::SpinNoIrq};
use smoltcp::{
    iface::SocketHandle,
    socket::{self, tcp as smol},
    wire::IpEndpoint,
};

use crate::{SOCKET_SET, ZcSeg, release_zc_page};

const STREAM_CAP: usize = 1024 * 1024;
const INITIAL_CAP: usize = 4 * 1024;
const PAGE_SIZE: usize = 4096;
const MAX_ZC_PAGES: usize = STREAM_CAP / PAGE_SIZE;

struct ZcQueue {
    data: Vec<ZcSeg>,
    head: usize,
    len: usize,
}

impl ZcQueue {
    const fn new() -> Self {
        Self {
            data: Vec::new(),
            head: 0,
            len: 0,
        }
    }

    fn ensure_alloc(&mut self) -> bool {
        if !self.data.is_empty() {
            return true;
        }
        let mut data = Vec::new();
        if data.try_reserve_exact(MAX_ZC_PAGES).is_err() {
            return false;
        }
        data.resize(MAX_ZC_PAGES, ZcSeg::default());
        self.data = data;
        true
    }

    fn push_slice(&mut self, segs: &[ZcSeg]) -> bool {
        let n = segs.len();
        if n == 0 {
            return true;
        }
        if self.len + n > MAX_ZC_PAGES || !self.ensure_alloc() {
            return false;
        }
        let tail = (self.head + self.len) & (MAX_ZC_PAGES - 1);
        let first = (MAX_ZC_PAGES - tail).min(n);
        self.data[tail..tail + first].copy_from_slice(&segs[..first]);
        if n > first {
            self.data[..n - first].copy_from_slice(&segs[first..]);
        }
        self.len += n;
        true
    }

    fn pop_to(&mut self, out: &mut [ZcSeg]) -> usize {
        let n = self.len.min(out.len());
        if n == 0 {
            return 0;
        }
        let first = (MAX_ZC_PAGES - self.head).min(n);
        out[..first].copy_from_slice(&self.data[self.head..self.head + first]);
        if n > first {
            out[first..n].copy_from_slice(&self.data[..n - first]);
            self.head = n - first;
        } else {
            self.head = (self.head + first) & (MAX_ZC_PAGES - 1);
        }
        self.len -= n;
        if self.len == 0 {
            self.head = 0;
        }
        n
    }

    #[inline]
    fn front(&self) -> Option<ZcSeg> {
        if self.len == 0 {
            None
        } else {
            Some(self.data[self.head])
        }
    }

    #[inline]
    fn front_mut(&mut self) -> Option<&mut ZcSeg> {
        if self.len == 0 {
            None
        } else {
            let head = self.head;
            Some(&mut self.data[head])
        }
    }

    #[inline]
    fn pop_front(&mut self) -> Option<ZcSeg> {
        let seg = self.front()?;
        self.len -= 1;
        self.head = (self.head + 1) & (MAX_ZC_PAGES - 1);
        if self.len == 0 {
            self.head = 0;
        }
        Some(seg)
    }
}

struct StreamRing {
    data: Vec<u8>,
    head: usize,
    len: usize,
    zc: ZcQueue,
    zc_bytes: usize,
}

impl StreamRing {
    const fn new() -> Self {
        Self {
            data: Vec::new(),
            head: 0,
            len: 0,
            zc: ZcQueue::new(),
            zc_bytes: 0,
        }
    }

    #[inline]
    fn capacity(&self) -> usize {
        self.data.len()
    }

    #[inline]
    fn reserved(&self) -> usize {
        self.len
    }

    #[inline]
    fn spare(&self) -> usize {
        self.data.len() - self.len
    }

    #[inline]
    fn read_slices(&self) -> (&[u8], &[u8]) {
        if self.len == 0 {
            return (&[], &[]);
        }
        let first = (self.data.len() - self.head).min(self.len);
        let a = &self.data[self.head..self.head + first];
        let b = if first < self.len {
            &self.data[..self.len - first]
        } else {
            &[]
        };
        (a, b)
    }

    #[inline]
    fn spare_slice(&mut self) -> &mut [u8] {
        if self.data.is_empty() || self.len == self.data.len() {
            return &mut [];
        }
        let cap = self.data.len();
        let tail = (self.head + self.len) & (cap - 1);
        let first = (cap - tail).min(cap - self.len);
        &mut self.data[tail..tail + first]
    }

    fn grow(&mut self, target: usize) -> bool {
        if target <= self.data.len() {
            return true;
        }
        let target = target.next_power_of_two().min(STREAM_CAP);
        let mut next = Vec::new();
        if next.try_reserve_exact(target).is_err() {
            return false;
        }
        next.resize(target, 0);
        if self.len > 0 {
            let cap = self.data.len();
            let first = (cap - self.head).min(self.len);
            next[..first].copy_from_slice(&self.data[self.head..self.head + first]);
            if first < self.len {
                next[first..self.len].copy_from_slice(&self.data[..self.len - first]);
            }
        }
        self.data = next;
        self.head = 0;
        true
    }

    fn reserve_for(&mut self, wanted: usize) -> bool {
        let used = self.reserved();
        let need = used.saturating_add(wanted);
        if need <= self.data.len() {
            return true;
        }
        let target = need.max(INITIAL_CAP);
        if self.data.is_empty() || target > self.data.len() {
            self.grow(target)
        } else {
            true
        }
    }

    #[inline]
    fn commit(&mut self, n: usize) {
        self.len += n;
    }

    #[inline]
    fn consume(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        let cap = self.data.len();
        self.head = (self.head + n) & (cap - 1);
        self.len -= n;
        if self.len == 0 {
            self.head = 0;
        }
    }

    #[inline]
    fn has_inline(&self) -> bool {
        self.len > 0
    }

    #[inline]
    fn has_zc(&self) -> bool {
        self.zc_bytes > 0
    }

    #[inline]
    fn total_len(&self) -> usize {
        self.len + self.zc_bytes
    }

    #[inline]
    fn front_zc_full_page(&self) -> bool {
        self.zc.front().is_some_and(|seg| seg.off == 0 && seg.len as usize == PAGE_SIZE)
    }

    #[inline]
    fn writable(&self) -> bool {
        if self.has_zc() {
            self.zc_bytes < STREAM_CAP && self.zc.len < MAX_ZC_PAGES
        } else {
            self.spare() > 0 || self.capacity() < STREAM_CAP
        }
    }

    /// Resolve the direct-map alias of a pinned page segment.
    #[inline]
    fn zc_kva(seg: &ZcSeg) -> *const u8 {
        (phys_to_virt(PhysAddr::from_usize(seg.pa)).as_usize() + seg.off as usize) as *const u8
    }

    /// Convert queued zero-copy pages into ordinary inline bytes so a later
    /// copied write or read can preserve FIFO byte-stream ordering.
    fn materialize_zc(&mut self) -> bool {
        if self.zc_bytes == 0 {
            return true;
        }
        let need = self.zc_bytes;
        if !self.reserve_for(need) {
            return false;
        }
        while let Some(seg) = self.zc.pop_front() {
            let mut off = seg.off as usize;
            let mut left = seg.len as usize;
            let kva = phys_to_virt(PhysAddr::from_usize(seg.pa)).as_usize();
            while left > 0 {
                let dst = self.spare_slice();
                if dst.is_empty() {
                    return false;
                }
                let n = left.min(dst.len());
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        (kva + off) as *const u8,
                        dst.as_mut_ptr(),
                        n,
                    );
                }
                self.commit(n);
                off += n;
                left -= n;
            }
            release_zc_page(seg.pa);
        }
        self.zc_bytes = 0;
        true
    }

    fn enqueue_zc(&mut self, segs: &[ZcSeg]) -> bool {
        let bytes: usize = segs.iter().map(|seg| seg.len as usize).sum();
        if bytes == 0 {
            return true;
        }
        if self.len != 0
            || self.zc.len + segs.len() > MAX_ZC_PAGES
            || self.zc_bytes + bytes > STREAM_CAP
        {
            return false;
        }
        if !self.zc.push_slice(segs) {
            return false;
        }
        self.zc_bytes += bytes;
        true
    }

    fn pop_zc_front(&mut self, out: &mut [ZcSeg]) -> usize {
        if !self.zc.front().is_some_and(|seg| seg.off == 0 && seg.len as usize == PAGE_SIZE) {
            return 0;
        }
        let n = self.zc.pop_to(out);
        self.zc_bytes -= n * PAGE_SIZE;
        n * PAGE_SIZE
    }

    fn consume_zc(&mut self, n: usize) {
        let mut left = n;
        while left > 0 {
            let Some(front) = self.zc.front_mut() else {
                break;
            };
            let take = left.min(front.len as usize);
            if take == front.len as usize {
                let pa = front.pa;
                self.zc.pop_front();
                release_zc_page(pa);
            } else {
                front.off += take as u32;
                front.len -= take as u32;
            }
            self.zc_bytes -= take;
            left -= take;
        }
    }

    fn drop_zc_pages(&mut self) {
        while let Some(seg) = self.zc.pop_front() {
            release_zc_page(seg.pa);
        }
        self.zc_bytes = 0;
    }
}

impl Drop for StreamRing {
    fn drop(&mut self) {
        self.drop_zc_pages();
    }
}

struct LoopbackConn {
    /// Receive ring for endpoint 0 / endpoint 1.
    rings: [Mutex<StreamRing>; 2],
    /// Local write half shut down (FIN sent to peer).
    shut_wr: [AtomicBool; 2],
    /// Local reader disallowed after shutdown(SHUT_RD).
    shut_rd: [AtomicBool; 2],
    /// Endpoint socket has been dropped.
    closed: [AtomicBool; 2],
    /// Waiters registered on endpoint 0 / endpoint 1.
    pollers: [PollSet; 2],
}

impl LoopbackConn {
    fn new() -> Self {
        Self {
            rings: [Mutex::new(StreamRing::new()), Mutex::new(StreamRing::new())],
            shut_wr: [AtomicBool::new(false), AtomicBool::new(false)],
            shut_rd: [AtomicBool::new(false), AtomicBool::new(false)],
            closed: [AtomicBool::new(false), AtomicBool::new(false)],
            pollers: [PollSet::new(), PollSet::new()],
        }
    }
}

struct LoopbackEntry {
    handles: [SocketHandle; 2],
    endpoints: [[IpEndpoint; 2]; 2],
    conn: Arc<LoopbackConn>,
}

static LOOPBACK_TABLE: SpinNoIrq<Vec<LoopbackEntry>> = SpinNoIrq::new(Vec::new());

pub(crate) struct LoopbackAttach {
    conn: Arc<LoopbackConn>,
    side: usize,
}

impl LoopbackAttach {
    #[inline]
    pub(crate) fn register(&self, waker: &core::task::Waker, events: axpoll::IoEvents) {
        if events.intersects(axpoll::IoEvents::IN | axpoll::IoEvents::OUT) {
            self.conn.pollers[self.side].register(waker);
        }
    }

    #[inline]
    pub(crate) fn unregister(&self, waker: &core::task::Waker, events: axpoll::IoEvents) {
        if events.intersects(axpoll::IoEvents::IN | axpoll::IoEvents::OUT) {
            self.conn.pollers[self.side].unregister(waker);
        }
    }

    pub(crate) fn send(&self, src: &mut (impl Read + IoBuf)) -> AxResult<usize> {
        let side = self.side;
        let peer = 1 - side;
        if self.conn.shut_wr[side].load(Ordering::Acquire) {
            return Err(AxError::NotConnected);
        }
        if self.conn.closed[peer].load(Ordering::Acquire) {
                return Err(AxError::BrokenPipe);
        }
        let want = src.remaining();
        if want == 0 {
            return Ok(0);
        }

        let mut ring = self.conn.rings[peer].lock();
        if ring.has_zc() && !ring.materialize_zc() {
            return Err(AxError::NoMemory);
        }
        if ring.spare() == 0 && ring.capacity() >= STREAM_CAP {
            return Err(AxError::WouldBlock);
        }
        if !ring.reserve_for(want.min(STREAM_CAP)) {
            return Err(AxError::NoMemory);
        }
        let slice = ring.spare_slice();
        if slice.is_empty() {
            return Err(AxError::WouldBlock);
        }
        let n = match src.read(slice) {
            Ok(n) => n,
            Err(err) => return Err(err),
        };
        ring.commit(n);
        drop(ring);
        if n > 0 {
            let _defer = axtask::future::defer_wake_preemption();
            self.conn.pollers[peer].wake();
        }
        Ok(n)
    }

    pub(crate) fn recv(&self, peek: bool, dst: &mut (impl Write + IoBufMut)) -> AxResult<usize> {
        let side = self.side;
        let peer = 1 - side;
        if dst.remaining_mut() == 0 {
            return Ok(0);
        }
        let mut ring = self.conn.rings[side].lock();
        if ring.total_len() == 0 {
            if self.conn.shut_wr[peer].load(Ordering::Acquire)
                || self.conn.closed[peer].load(Ordering::Acquire)
            {
                return Ok(0);
            }
            return Err(AxError::WouldBlock);
        }
        if ring.has_zc() {
            let seg = ring.zc.front().unwrap();
            let take = (seg.len as usize).min(dst.remaining_mut());
            let data = unsafe { core::slice::from_raw_parts(StreamRing::zc_kva(&seg), take) };
            let n = match dst.write(data) {
                Ok(n) => n,
                Err(err) => return Err(err),
            };
            if !peek {
                ring.consume_zc(n);
            }
            drop(ring);
            if !peek && n > 0 {
                let _defer = axtask::future::defer_wake_preemption();
                self.conn.pollers[peer].wake();
            }
            return Ok(n);
        }
        let (first, _second) = ring.read_slices();
        let n = match dst.write(first) {
            Ok(n) => n,
            Err(err) => return Err(err),
        };
        if !peek {
            ring.consume(n);
        }
        drop(ring);
        if !peek && n > 0 {
            let _defer = axtask::future::defer_wake_preemption();
            self.conn.pollers[peer].wake();
        }
        Ok(n)
    }

    pub(crate) fn poll_state(&self, rx_closed: bool, state_closed: bool) -> (bool, bool, bool) {
        let side = self.side;
        let peer = 1 - side;
        let peer_closed =
            self.conn.closed[peer].load(Ordering::Acquire) || self.conn.shut_wr[peer].load(Ordering::Acquire);
        let readable = !rx_closed
            && (self.conn.rings[side].lock().total_len() > 0 || peer_closed);
        let writable = if state_closed || self.conn.shut_wr[side].load(Ordering::Acquire) {
            true
        } else if self.conn.closed[peer].load(Ordering::Acquire) {
            false
        } else {
            let ring = self.conn.rings[peer].lock();
            ring.writable()
        };
        (readable, writable, peer_closed)
    }

    /// Page-ready predicate for zero-copy receive. Inline/EOF/partial front
    /// states request the ordinary copy path (returns `Ok(false)`).
    pub(crate) fn zc_ready(&self) -> AxResult<bool> {
        let side = self.side;
        let peer = 1 - side;
        let ring = self.conn.rings[side].lock();
        if ring.has_inline()
            || (ring.has_zc() && !ring.front_zc_full_page())
        {
            return Ok(false);
        }
        if ring.has_zc() {
            return Ok(true);
        }
        if self.conn.shut_wr[peer].load(Ordering::Acquire)
            || self.conn.closed[peer].load(Ordering::Acquire)
        {
            return Ok(false);
        }
        Err(AxError::WouldBlock)
    }

    /// Pop full pages without releasing their pinned references. The caller
    /// must either install them into user page tables or return them.
    pub(crate) fn try_pop_zc_ready(&self, out: &mut [ZcSeg]) -> Option<usize> {
        let side = self.side;
        let peer = 1 - side;
        let mut ring = self.conn.rings[side].try_lock()?;
        if ring.has_inline() || !ring.has_zc() || !ring.front_zc_full_page() {
            return None;
        }
        let n = ring.pop_zc_front(out);
        if n == 0 {
            return None;
        }
        drop(ring);
        let _defer = axtask::future::defer_wake_preemption();
        self.conn.pollers[peer].wake();
        Some(n)
    }

    /// Try to append a batch of full pinned pages to the peer stream.
    /// Returning `Ok(false)` tells the caller to use the ordinary copy path.
    pub(crate) fn enqueue_zc(&self, segs: &[ZcSeg]) -> AxResult<bool> {
        let side = self.side;
        let peer = 1 - side;
        if self.conn.shut_wr[side].load(Ordering::Acquire) {
            return Err(AxError::NotConnected);
        }
        if self.conn.closed[peer].load(Ordering::Acquire) {
            return Err(AxError::BrokenPipe);
        }
        let mut ring = self.conn.rings[peer].lock();
        if ring.has_inline() {
            return Ok(false);
        }
        if ring.zc.len + segs.len() > MAX_ZC_PAGES
            || ring.zc_bytes + segs.iter().map(|s| s.len as usize).sum::<usize>() > STREAM_CAP
        {
            return Err(AxError::WouldBlock);
        }
        if !ring.enqueue_zc(segs) {
            return Ok(false);
        }
        drop(ring);
        let _defer = axtask::future::defer_wake_preemption();
        self.conn.pollers[peer].wake();
        Ok(true)
    }

    pub(crate) fn shutdown_write(&self) {
        let side = self.side;
        self.conn.shut_wr[side].store(true, Ordering::Release);
        let _defer = axtask::future::defer_wake_preemption();
        self.conn.pollers[1 - side].wake();
        self.conn.pollers[side].wake();
    }

    pub(crate) fn shutdown_read(&self) {
        let side = self.side;
        self.conn.shut_rd[side].store(true, Ordering::Release);
    }

    pub(crate) fn close(&self) {
        let side = self.side;
        self.conn.shut_wr[side].store(true, Ordering::Release);
        self.conn.closed[side].store(true, Ordering::Release);
        let _defer = axtask::future::defer_wake_preemption();
        self.conn.pollers[1 - side].wake();
        self.conn.pollers[side].wake();
    }
}

fn lookup(handle: SocketHandle, local: IpEndpoint, remote: IpEndpoint) -> Option<LoopbackAttach> {
    let mut table = LOOPBACK_TABLE.lock();
    let mut stale = None;
    for (idx, entry) in table.iter().enumerate() {
        for side in 0..2 {
            if entry.handles[side] == handle {
                if entry.endpoints[side] == [local, remote] {
                    return Some(LoopbackAttach {
                        conn: entry.conn.clone(),
                        side,
                    });
                }
                stale = Some(idx);
            }
        }
    }
    if let Some(idx) = stale {
        table.swap_remove(idx);
    }
    None
}

/// Attach a connected loopback socket pair once both established endpoints
/// are visible in the socket set. Returns `None` for non-loopback sockets or
/// when the peer endpoint is not present.
pub(crate) fn attach(handle: SocketHandle) -> Option<Arc<LoopbackAttach>> {
    let (local, remote, peer, peer_endpoints) = {
        let sockets = SOCKET_SET.inner.lock();
        let me = sockets.get::<smol::Socket>(handle);
        if matches!(me.state(), smol::State::Closed | smol::State::Listen) {
            return None;
        }
        let local = me.local_endpoint()?;
        let remote = me.remote_endpoint()?;
        if !remote.addr.is_loopback() || !local.addr.is_loopback() {
            return None;
        }
        if let Some(att) = lookup(handle, local, remote) {
            return Some(Arc::new(att));
        }
        let mut peer = None;
        for (candidate, socket) in sockets.iter() {
            if candidate == handle {
                continue;
            }
            let socket::Socket::Tcp(other) = socket else {
                continue;
            };
            if let (Some(other_local), Some(other_remote)) =
                (other.local_endpoint(), other.remote_endpoint())
                && other_local == remote
                && other_remote == local
                && !matches!(other.state(), smol::State::Listen | smol::State::Closed)
            {
                peer = Some((candidate, [other_local, other_remote]));
                break;
            }
        }
        let (peer, peer_endpoints) = peer?;
        (local, remote, peer, peer_endpoints)
    };

    let mut table = LOOPBACK_TABLE.lock();
    for entry in table.iter() {
        for side in 0..2 {
            if entry.handles[side] == handle && entry.endpoints[side] == [local, remote] {
                return Some(Arc::new(LoopbackAttach {
                    conn: entry.conn.clone(),
                    side,
                }));
            }
        }
    }
    let conn = Arc::new(LoopbackConn::new());
    table.push(LoopbackEntry {
        handles: [handle, peer],
        endpoints: [[local, remote], peer_endpoints],
        conn: conn.clone(),
    });
    Some(Arc::new(LoopbackAttach { conn, side: 0 }))
}

/// Drop bookkeeping for a closed endpoint. Removing the entry immediately
/// prevents a reused socket handle from resolving to a stale peer.
pub(crate) fn detach(handle: SocketHandle) {
    let mut table = LOOPBACK_TABLE.lock();
    if let Some(idx) = table
        .iter()
        .position(|entry| entry.handles[0] == handle || entry.handles[1] == handle)
    {
        table.swap_remove(idx);
    }
}
