//! Direct IPv4 loopback UDP delivery with optional page-pinned payloads.
//!
//! Small or unaligned datagrams continue through smoltcp's packet ring. Once
//! a page-aligned sender uses the zero-copy path, matching loopback traffic
//! for that socket is queued here in strict FIFO order, with an inline `Vec`
//! variant preserving ordering against any later copied datagram.

use alloc::{collections::VecDeque, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axerrno::{AxError, AxResult};
use axhal::mem::{PhysAddr, phys_to_virt};
use axio::prelude::*;
use axpoll::PollSet;
use axsync::{Mutex, spin::SpinNoIrq};
use smoltcp::{
    iface::SocketHandle,
    socket,
    wire::{IpAddress, IpEndpoint},
};

use crate::{
    SOCKET_SET, ZcSeg,
    consts::UDP_RX_BUF_LEN,
    release_zc_page,
};

pub(crate) const ZC_UDP_PAGES: usize = 16;
const ZC_UDP_CAP: usize = UDP_RX_BUF_LEN;

pub(crate) enum UdpPayload {
    Zc {
        n: u8,
        segs: [ZcSeg; ZC_UDP_PAGES],
        len: usize,
    },
    Bytes(Vec<u8>),
}

impl UdpPayload {
    #[inline]
    pub(crate) fn len(&self) -> usize {
        match self {
            UdpPayload::Zc { len, .. } => *len,
            UdpPayload::Bytes(bytes) => bytes.len(),
        }
    }

    pub(crate) fn write_to(&self, dst: &mut impl Write) -> AxResult<usize> {
        match self {
            UdpPayload::Bytes(bytes) => dst.write(bytes).map_err(Into::into),
            UdpPayload::Zc { n, segs, .. } => {
                let mut done = 0usize;
                for seg in &segs[..*n as usize] {
                    let kva = phys_to_virt(PhysAddr::from_usize(seg.pa)).as_usize() + seg.off as usize;
                    let data = unsafe { core::slice::from_raw_parts(kva as *const u8, seg.len as usize) };
                    let written = dst.write(data)?;
                    done += written;
                    if written < data.len() {
                        break;
                    }
                }
                Ok(done)
            }
        }
    }
}

pub(crate) struct UdpZcPacket {
    pub(crate) src: IpEndpoint,
    pub(crate) payload: UdpPayload,
}

impl Drop for UdpZcPacket {
    fn drop(&mut self) {
        if let UdpPayload::Zc { n, segs, .. } = &self.payload {
            for seg in &segs[..*n as usize] {
                release_zc_page(seg.pa);
            }
        }
    }
}

pub(crate) struct UdpZcQueue {
    pub(crate) pkts: Mutex<VecDeque<UdpZcPacket>>,
    pub(crate) bytes: AtomicUsize,
    pub(crate) count: AtomicUsize,
    pub(crate) waiters: PollSet,
}

impl UdpZcQueue {
    fn new() -> Self {
        Self {
            pkts: Mutex::new(VecDeque::new()),
            bytes: AtomicUsize::new(0),
            count: AtomicUsize::new(0),
            waiters: PollSet::new(),
        }
    }

    #[inline]
    pub(crate) fn has_packets(&self) -> bool {
        self.count.load(Ordering::Acquire) != 0
    }

    #[inline]
    pub(crate) fn is_pressured(&self) -> bool {
        let bytes = self.bytes.load(Ordering::Relaxed);
        ZC_UDP_CAP != 0 && bytes.saturating_mul(4) >= ZC_UDP_CAP.saturating_mul(3)
            || self.count.load(Ordering::Relaxed) >= 512
    }

    #[inline]
    pub(crate) fn pressure_released(&self) -> bool {
        let bytes = self.bytes.load(Ordering::Relaxed);
        ZC_UDP_CAP == 0 || bytes.saturating_mul(4) <= ZC_UDP_CAP
    }

    pub(crate) fn push_zc(&self, src: IpEndpoint, segs: &[ZcSeg], total: usize) -> AxResult<()> {
        if segs.len() > ZC_UDP_PAGES {
            return Err(AxError::InvalidInput);
        }
        let mut pkts = self.pkts.lock();
        let cur = self.bytes.load(Ordering::Relaxed);
        if cur.saturating_add(total) > ZC_UDP_CAP
            || self.count.load(Ordering::Relaxed) >= 1024
        {
            return Err(AxError::WouldBlock);
        }
        let mut arr = [ZcSeg::default(); ZC_UDP_PAGES];
        arr[..segs.len()].copy_from_slice(segs);
        pkts.push_back(UdpZcPacket {
            src,
            payload: UdpPayload::Zc {
                n: segs.len() as u8,
                segs: arr,
                len: total,
            },
        });
        self.bytes.fetch_add(total, Ordering::Release);
        self.count.fetch_add(1, Ordering::Release);
        drop(pkts);
        let _defer = axtask::future::defer_wake_preemption();
        self.waiters.wake();
        if self.is_pressured() {
            crate::set_udp_rx_pressure();
        }
        Ok(())
    }

    pub(crate) fn push_bytes(&self, src: IpEndpoint, payload: Vec<u8>) {
        let len = payload.len();
        let mut pkts = self.pkts.lock();
        if self.bytes.load(Ordering::Relaxed).saturating_add(len) > ZC_UDP_CAP
            || self.count.load(Ordering::Relaxed) >= 1024
        {
            return;
        }
        pkts.push_back(UdpZcPacket {
            src,
            payload: UdpPayload::Bytes(payload),
        });
        self.bytes.fetch_add(len, Ordering::Release);
        self.count.fetch_add(1, Ordering::Release);
        drop(pkts);
        let _defer = axtask::future::defer_wake_preemption();
        self.waiters.wake();
        if self.is_pressured() {
            crate::set_udp_rx_pressure();
        }
    }

    pub(crate) fn pop_front(&self) -> Option<UdpZcPacket> {
        let mut pkts = self.pkts.lock();
        let pkt = pkts.pop_front()?;
        let len = pkt.payload.len();
        self.bytes.fetch_sub(len, Ordering::Release);
        self.count.fetch_sub(1, Ordering::Release);
        Some(pkt)
    }

    pub(crate) fn with_front<R>(&self, f: impl FnOnce(&UdpZcPacket) -> R) -> Option<R> {
        let pkts = self.pkts.lock();
        pkts.front().map(f)
    }

    pub(crate) fn try_pop_zc_ready(&self, out: &mut [ZcSeg]) -> Option<usize> {
        let mut pkts = self.pkts.try_lock()?;
        let front = pkts.front_mut()?;
        let UdpPayload::Zc { n, segs, len } = &mut front.payload else {
            return None;
        };
        let n_pages = *n as usize;
        if n_pages == 0
            || n_pages > out.len()
            || *len != n_pages * 4096
            || !segs[..n_pages]
                .iter()
                .all(|seg| seg.off == 0 && seg.len as usize == 4096)
        {
            return None;
        }
        out[..n_pages].copy_from_slice(&segs[..n_pages]);
        *n = 0;
        let len = *len;
        let _ = pkts.pop_front();
        self.bytes.fetch_sub(len, Ordering::Release);
        self.count.fetch_sub(1, Ordering::Release);
        drop(pkts);
        Some(len)
    }

    /// Snapshot the front packet's metadata and payload kind for readiness.
    pub(crate) fn front_zc_ready(&self) -> bool {
        let pkts = self.pkts.lock();
        let Some(front) = pkts.front() else {
            return false;
        };
        match &front.payload {
            UdpPayload::Zc { n, segs, len } => {
                let n = *n as usize;
                n > 0
                    && *len == n * 4096
                    && segs[..n]
                        .iter()
                        .all(|seg| seg.off == 0 && seg.len as usize == 4096)
            }
            UdpPayload::Bytes(_) => false,
        }
    }

    pub(crate) fn clear_and_release(&self) {
        let mut pkts = self.pkts.lock();
        pkts.clear();
        self.bytes.store(0, Ordering::Release);
        self.count.store(0, Ordering::Release);
    }
}

static ZC_UDP_ACTIVE: AtomicBool = AtomicBool::new(false);
static UDP_ZC_QUEUES: SpinNoIrq<Vec<(SocketHandle, Arc<UdpZcQueue>)>> =
    SpinNoIrq::new(Vec::new());

#[inline]
pub(crate) fn zc_active() -> bool {
    ZC_UDP_ACTIVE.load(Ordering::Acquire)
}

#[inline]
fn activate() {
    ZC_UDP_ACTIVE.store(true, Ordering::Release);
}

pub(crate) fn register_queue(handle: SocketHandle) -> Arc<UdpZcQueue> {
    let queue = Arc::new(UdpZcQueue::new());
    let mut table = UDP_ZC_QUEUES.lock();
    table.push((handle, queue.clone()));
    queue
}

pub(crate) fn unregister_queue(handle: SocketHandle) {
    let removed = {
        let mut table = UDP_ZC_QUEUES.lock();
        table
            .iter()
            .position(|(h, _)| *h == handle)
            .map(|i| table.swap_remove(i).1)
    };
    if let Some(queue) = removed {
        queue.clear_and_release();
    }
}

pub(crate) fn lookup_queue(handle: SocketHandle) -> Option<Arc<UdpZcQueue>> {
    let table = UDP_ZC_QUEUES.lock();
    table
        .iter()
        .find(|(h, _)| *h == handle)
        .map(|(_, queue)| queue.clone())
}

pub(crate) fn any_pressured() -> bool {
    if !zc_active() {
        return false;
    }
    let table = UDP_ZC_QUEUES.lock();
    table.iter().any(|(_, queue)| queue.is_pressured())
}

pub(crate) enum LoopbackZcDelivery {
    Delivered,
    Dropped,
    Fallback,
}

/// Attempt to queue a page-pinned datagram on exactly one matching receiver.
pub(crate) fn deliver_loopback_udp4_zc(
    sender: SocketHandle,
    source_addr: IpAddress,
    dst: IpEndpoint,
    segs: &[ZcSeg],
    total: usize,
) -> AxResult<LoopbackZcDelivery> {
    if !dst.addr.is_loopback()
        || matches!(dst.addr, IpAddress::Ipv4(addr) if addr.is_broadcast())
        || segs.is_empty()
        || segs.len() > ZC_UDP_PAGES
    {
        return Ok(LoopbackZcDelivery::Fallback);
    }

    let (queue, dropped) = {
        let sockets = SOCKET_SET.inner.lock();
        let sender_socket = sockets.get::<smoltcp::socket::udp::Socket>(sender);
        if !sender_socket.is_open() {
            return Err(AxError::NotConnected);
        }
        let source_endpoint = IpEndpoint {
            addr: source_addr,
            port: sender_socket.endpoint().port,
        };
        let mut target: Option<SocketHandle> = None;
        let mut endpoint_matched = false;
        let mut accepted_matches = 0usize;
        for (handle, sock) in sockets.iter() {
            let socket::Socket::Udp(udp) = sock else {
                continue;
            };
            let endpoint = udp.endpoint();
            let address_matches = match endpoint.addr {
                None => true,
                Some(addr) => addr.is_unspecified() || addr == dst.addr,
            };
            if endpoint.port != dst.port || !address_matches {
                continue;
            }
            endpoint_matched = true;
            // Just like `enqueue_loopback`, a connected receiver only accepts
            // its configured peer; skip mismatched connected sockets.
            let accepts_peer = match udp.remote_endpoint() {
                Some(expected) => {
                    (expected.addr.is_unspecified() || expected.addr == source_endpoint.addr)
                        && (expected.port == 0 || expected.port == source_endpoint.port)
                }
                None => true,
            };
            if !accepts_peer {
                continue;
            }
            accepted_matches += 1;
            if accepted_matches > 1 {
                return Ok(LoopbackZcDelivery::Fallback);
            }
            target = Some(handle);
        }
        match target {
            None if endpoint_matched => (None, true),
            None => return Ok(LoopbackZcDelivery::Fallback),
            Some(target_handle) => {
                let Some(queue) = lookup_queue(target_handle) else {
                    return Ok(LoopbackZcDelivery::Fallback);
                };
                if sockets
                    .get::<smoltcp::socket::udp::Socket>(target_handle)
                    .recv_queue()
                    > 0
                {
                    return Ok(LoopbackZcDelivery::Fallback);
                }
                let source_endpoint = IpEndpoint {
                    addr: source_addr,
                    port: sender_socket.endpoint().port,
                };
                // `sender_socket` borrow ends; queue push does not touch sockets.
                (Some((queue, source_endpoint)), false)
            }
        }
    };

    if dropped {
        return Ok(LoopbackZcDelivery::Dropped);
    }
    let (queue, source_endpoint) = queue.unwrap();
    queue.push_zc(source_endpoint, segs, total)?;
    activate();
    Ok(LoopbackZcDelivery::Delivered)
}
