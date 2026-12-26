// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::{sync::Arc, vec, vec::Vec};
use core::{
    cell::Cell,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    task::{Context, Waker},
};

use axerrno::{AxError, AxResult, LinuxError, ax_bail, ax_err_type};
use axio::prelude::*;
use axpoll::{IoEvents, PollSet, Pollable};
use axsync::Mutex;
use smoltcp::{
    iface::SocketHandle,
    phy::PacketMeta,
    socket::udp::{self as smol, UdpMetadata},
    storage::PacketMetadata,
    wire::{IpAddress, IpEndpoint, IpListenEndpoint},
};
use spin::RwLock;

use crate::{
    RecvFlags, RecvOptions, SOCKET_SET, SendFlags, SendOptions, Shutdown, SocketAddrEx, SocketOps,
    ZcSeg,
    check_local_ip,
    loopback_udp::{self, UdpZcQueue, ZC_UDP_PAGES},
    consts::{MAX_SOCK_BUF, UDP_RX_BUF_LEN, UDP_RX_METADATA, UDP_TX_BUF_LEN, UDP_TX_METADATA},
    general::GeneralOptions,
    get_service,
    options::{Configurable, GetSocketOption, SetSocketOption},
    poll_interfaces,
    service::MulticastSocketKind,
};

pub(crate) fn new_udp_socket() -> smol::Socket<'static> {
    // TODO(mivik): buffer size
    smol::Socket::new(
        smol::PacketBuffer::new(
            vec![PacketMetadata::EMPTY; UDP_RX_METADATA],
            vec![0; UDP_RX_BUF_LEN],
        ),
        smol::PacketBuffer::new(
            vec![PacketMetadata::EMPTY; UDP_TX_METADATA],
            vec![0; UDP_TX_BUF_LEN],
        ),
    )
}

/// A UDP socket that provides POSIX-like APIs.
pub struct UdpSocket {
    handle: SocketHandle,
    local_addr: RwLock<Option<IpEndpoint>>,
    peer_addr: RwLock<Option<(IpEndpoint, IpAddress)>>,

    general: GeneralOptions,
    rx_shutdown: AtomicBool,
    // Preserve the shutdown event for receives already waiting across bind.
    rx_shutdown_generation: AtomicU64,
    poll_rx_shutdown: PollSet,
    /// Multi-waiter poll set; smoltcp's single rx/tx waker points here.
    waiters: Arc<PollSet>,
    smol_waker: Waker,
    zc_queue: Arc<UdpZcQueue>,
}

impl UdpSocket {
    /// Creates a new UDP socket.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let waiters = Arc::new(PollSet::new());
        let smol_waker = Waker::from(waiters.clone());
        let mut socket = new_udp_socket();
        socket.register_recv_waker(&smol_waker);
        socket.register_send_waker(&smol_waker);
        let handle = SOCKET_SET.add(socket);
        let general = GeneralOptions::new();
        // A receive may start before bind, so it must wake on any interface.
        general.set_device_mask(u32::MAX);
        let zc_queue = loopback_udp::register_queue(handle);

        Self {
            handle,
            local_addr: RwLock::new(None),
            peer_addr: RwLock::new(None),
            general,
            rx_shutdown: AtomicBool::new(false),
            rx_shutdown_generation: AtomicU64::new(0),
            poll_rx_shutdown: PollSet::new(),
            waiters,
            smol_waker,
            zc_queue,
        }
    }

    fn with_smol_socket<R>(&self, f: impl FnOnce(&mut smol::Socket) -> R) -> R {
        SOCKET_SET.with_socket_mut::<smol::Socket, _, _>(self.handle, f)
    }

    fn remote_endpoint(&self) -> AxResult<(IpEndpoint, IpAddress)> {
        match self.peer_addr.try_read() {
            Some(addr) => addr.ok_or(AxError::NotConnected),
            None => Err(AxError::NotConnected),
        }
    }

    #[inline]
    pub fn zc_send_supported(&self) -> bool {
        self.peer_addr
            .try_read()
            .is_some_and(|g| {
                g.as_ref().is_some_and(|(ep, _)| {
                    matches!(ep.addr, IpAddress::Ipv4(addr) if addr.is_loopback() && !addr.is_broadcast())
                })
            })
    }

    #[inline]
    pub fn zc_recv_supported(&self) -> bool {
        self.local_addr.try_read().is_some_and(|g| g.is_some())
    }

    fn try_send_zc_once(
        &self,
        segs: &[ZcSeg],
        remote_addr: IpEndpoint,
        source_addr: IpAddress,
        total: usize,
    ) -> AxResult<bool> {
        if crate::udp_rx_pressure() && crate::loopback_udp_destination_congested(remote_addr) {
            return Err(AxError::WouldBlock);
        }
        match loopback_udp::deliver_loopback_udp4_zc(
            self.handle,
            source_addr,
            remote_addr,
            segs,
            total,
        )? {
            loopback_udp::LoopbackZcDelivery::Delivered => Ok(true),
            loopback_udp::LoopbackZcDelivery::Dropped => {
                crate::release_zc_pages(segs);
                Ok(true)
            }
            loopback_udp::LoopbackZcDelivery::Fallback => Ok(false),
        }
    }

    pub fn send_zc(&self, segs: &[ZcSeg], flags: SendFlags) -> AxResult<bool> {
        let (remote_addr, source_addr) = match self.remote_endpoint() {
            Ok(v) => v,
            Err(_) => return Ok(false),
        };
        if !matches!(
            remote_addr.addr,
            IpAddress::Ipv4(addr) if addr.is_loopback() && !addr.is_broadcast()
        ) {
            return Ok(false);
        }
        let Some(local) = *self.local_addr.read() else {
            return Ok(false);
        };
        if local.port == 0 {
            return Ok(false);
        }
        if remote_addr.port == 0 || remote_addr.addr.is_unspecified() {
            return Err(AxError::InvalidInput);
        }
        let total: usize = segs.iter().map(|seg| seg.len as usize).sum();
        if segs.is_empty()
            || segs.len() > ZC_UDP_PAGES
            || total == 0
            || total > u16::MAX as usize - 28
            || segs
                .iter()
                .any(|seg| seg.off != 0 || seg.len as usize != 4096)
        {
            return Ok(false);
        }
        if self.general.dont_route() && get_service().route_uses_gateway(&remote_addr.addr) {
            return Err(AxError::from(LinuxError::ENETUNREACH));
        }
        let force_nonblock = flags.contains(SendFlags::DONTWAIT);
        match self.try_send_zc_once(segs, remote_addr, source_addr, total) {
            Ok(result) => return Ok(result),
            Err(err) if err == AxError::WouldBlock && !force_nonblock => {}
            Err(err) => return Err(err),
        }
        self.general.send_poller_without_post_poll(self, force_nonblock, || {
            self.try_send_zc_once(segs, remote_addr, source_addr, total)
        })
    }

    pub fn wait_zc_ready(&self) -> AxResult<bool> {
        let shutdown_generation = self.rx_shutdown_generation.load(Ordering::Acquire);
        let queue = self.zc_queue.clone();
        self.general.recv_poller_with(self, false, || {
            let bound = self.local_addr.read().is_some();
            if self.rx_shutdown.load(Ordering::Acquire)
                || self.rx_shutdown_generation.load(Ordering::Acquire) != shutdown_generation
            {
                return Ok(false);
            }
            if !bound {
                return Ok(false);
            }
            if queue.front_zc_ready() {
                return Ok(true);
            }
            if queue.has_packets() {
                return Ok(false);
            }
            self.with_smol_socket(|socket| {
                if !socket.is_open() || socket.can_recv() {
                    Ok(false)
                } else {
                    Err(AxError::WouldBlock)
                }
            })
        })
    }

    pub fn try_pop_zc_ready(&self, out: &mut [ZcSeg]) -> Option<usize> {
        let n = self.zc_queue.try_pop_zc_ready(out)?;
        if crate::udp_rx_pressure() && self.zc_queue.pressure_released() {
            crate::recompute_udp_rx_pressure(true);
        }
        Some(n)
    }

    fn try_recv_zc_queue(
        &self,
        dst: &mut impl Write,
        remote_addr: &mut Option<&mut SocketAddrEx>,
        from_set: &mut Option<&mut bool>,
        flags: RecvFlags,
        check_pressure_release: &mut bool,
    ) -> Option<AxResult<usize>> {
        if !self.zc_queue.has_packets() {
            return None;
        }
        let peek = flags.contains(RecvFlags::PEEK);
        if peek {
            return self.zc_queue.with_front(|pkt| -> AxResult<usize> {
                if let Some(remote) = remote_addr.as_mut() {
                    **remote = SocketAddrEx::Ip(pkt.src.into());
                }
                if let Some(from_set) = from_set.as_mut() {
                    **from_set = true;
                }
                let src_len = pkt.payload.len();
                let read = pkt.payload.write_to(dst)?;
                if crate::udp_rx_pressure() && self.zc_queue.pressure_released() {
                    *check_pressure_release = true;
                }
                if read < src_len {
                    warn!("UDP message truncated: {} -> {} bytes", src_len, read);
                }
                Ok(if flags.contains(RecvFlags::TRUNCATE) {
                    src_len
                } else {
                    read
                })
            });
        }
        let pkt = self.zc_queue.pop_front()?;
        if let Some(remote) = remote_addr.as_mut() {
            **remote = SocketAddrEx::Ip(pkt.src.into());
        }
        if let Some(from_set) = from_set.as_mut() {
            **from_set = true;
        }
        let src_len = pkt.payload.len();
        let write_result = pkt.payload.write_to(dst);
        drop(pkt);
        if crate::udp_rx_pressure() && self.zc_queue.pressure_released() {
            *check_pressure_release = true;
        }
        let read = match write_result {
            Ok(read) => read,
            Err(err) => return Some(Err(err)),
        };
        if read < src_len {
            warn!("UDP message truncated: {} -> {} bytes", src_len, read);
        }
        Some(Ok(if flags.contains(RecvFlags::TRUNCATE) {
            src_len
        } else {
            read
        }))
    }
}

impl Configurable for UdpSocket {
    fn get_option_inner(&self, option: &mut GetSocketOption) -> AxResult<bool> {
        use GetSocketOption as O;

        match option {
            O::SendBuffer(size) | O::SendBufferForce(size) => {
                **size = self.with_smol_socket(|socket| socket.payload_send_capacity());
                return Ok(true);
            }
            O::ReceiveBuffer(size) | O::ReceiveBufferForce(size) => {
                **size = self.with_smol_socket(|socket| socket.payload_recv_capacity());
                return Ok(true);
            }
            _ => {}
        }
        if self.general.get_option_inner(option)? {
            return Ok(true);
        }
        match option {
            O::Ttl(ttl) => {
                self.with_smol_socket(|socket| {
                    **ttl = socket.hop_limit().unwrap_or(64);
                });
            }
            O::MulticastAll(enabled) => {
                self.with_smol_socket(|socket| **enabled = socket.multicast_all());
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn set_option_inner(&self, option: SetSocketOption) -> AxResult<bool> {
        use SetSocketOption as O;

        match option {
            O::SendBuffer(size) | O::SendBufferForce(size) => {
                let effective = (*size)
                    .saturating_mul(2)
                    .clamp(UDP_TX_BUF_LEN, MAX_SOCK_BUF);
                self.with_smol_socket(|socket| socket.set_send_buffer_size(effective))
                    .map_err(|_| AxError::NoMemory)?;
                let _ = self
                    .general
                    .set_option_inner(SetSocketOption::SendBufferForce(&effective));
                return Ok(true);
            }
            O::ReceiveBuffer(size) | O::ReceiveBufferForce(size) => {
                let effective = (*size)
                    .saturating_mul(2)
                    .clamp(UDP_RX_BUF_LEN, MAX_SOCK_BUF);
                self.with_smol_socket(|socket| socket.set_recv_buffer_size(effective))
                    .map_err(|_| AxError::NoMemory)?;
                let _ = self
                    .general
                    .set_option_inner(SetSocketOption::ReceiveBufferForce(&effective));
                crate::recompute_udp_rx_pressure(true);
                return Ok(true);
            }
            _ => {}
        }
        if self.general.set_option_inner(option)? {
            return Ok(true);
        }
        match option {
            O::Ttl(ttl) => {
                self.with_smol_socket(|socket| {
                    socket.set_hop_limit(Some(*ttl));
                });
            }
            O::JoinMulticastGroup(group) => {
                get_service().join_multicast_group(self.handle, *group, MulticastSocketKind::Udp)?
            }
            O::LeaveMulticastGroup(group) => get_service().leave_multicast_group(
                self.handle,
                *group,
                MulticastSocketKind::Udp,
            )?,
            O::MulticastAll(enabled) => {
                self.with_smol_socket(|socket| socket.set_multicast_all(*enabled));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
impl SocketOps for UdpSocket {
    fn bind(&self, local_addr: SocketAddrEx) -> AxResult {
        let mut local_addr = local_addr.into_ip()?;
        if !local_addr.ip().is_unspecified() {
            check_local_ip(local_addr.ip().into())?;
        }
        if local_addr.port() == 0 {
            local_addr.set_port(get_ephemeral_port()?);
        }
        if self.local_addr.read().is_some() {
            ax_bail!(InvalidInput, "already bound");
        }

        let local_endpoint = IpEndpoint::from(local_addr);
        let endpoint = IpListenEndpoint {
            addr: (!local_endpoint.addr.is_unspecified()).then_some(local_endpoint.addr),
            port: local_endpoint.port,
        };

        if !self.general.reuse_address() {
            // Check if the address is already in use
            SOCKET_SET.bind_check(local_endpoint.addr, local_endpoint.port)?;
        }

        self.with_smol_socket(|socket| {
            socket.bind(endpoint).map_err(|e| match e {
                smol::BindError::InvalidState => ax_err_type!(InvalidInput, "already bound"),
                smol::BindError::Unaddressable => ax_err_type!(ConnectionRefused, "unaddressable"),
            })
        })?;
        self.general
            .set_device_mask(get_service().device_mask_for(&endpoint));

        // Publish the bound endpoint without holding a spin lock while
        // calling smoltcp or waking waiters.
        let rx_was_shutdown = {
            let mut guard = self.local_addr.write();
            if guard.is_some() {
                ax_bail!(InvalidInput, "already bound");
            }
            *guard = Some(local_endpoint);
            // A failed unbound SHUT_RD wakes current readers, but a later bind
            // makes new reads usable without reviving operations in flight.
            let rx_was_shutdown = self.rx_shutdown.swap(false, Ordering::AcqRel);
            if rx_was_shutdown {
                self.rx_shutdown_generation.fetch_add(1, Ordering::AcqRel);
            }
            rx_was_shutdown
        };
        if rx_was_shutdown {
            self.poll_rx_shutdown.wake();
        }
        info!("UDP socket {}: bound on {}", self.handle, endpoint);
        Ok(())
    }

    fn connect(&self, remote_addr: SocketAddrEx) -> AxResult {
        let remote_addr = remote_addr.into_ip()?;
        if self.local_addr.read().is_none() {
            self.bind(SocketAddrEx::Ip(SocketAddr::new(
                IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                0,
            )))?;
        }

        let remote_addr = IpEndpoint::from(remote_addr);
        if self.general.dont_route()
            && get_service().route_uses_gateway(&remote_addr.addr)
        {
            return Err(AxError::from(LinuxError::ENETUNREACH));
        }
        let src = get_service()
            .get_source_address(&remote_addr.addr)
            .ok_or(AxError::from(LinuxError::ENETUNREACH))?;
        let local = self.local_addr.read().clone();
        if let Some(local) = local
            && !local.addr.is_unspecified()
            && local.addr != src
        {
            return Err(AxError::from(LinuxError::ENETUNREACH));
        }
        // Packet processing shares the socket-set lock, so both peer states
        // change atomically with respect to incoming datagrams.
        self.with_smol_socket(|socket| socket.set_remote_endpoint(Some(remote_addr)));
        *self.peer_addr.write() = Some((remote_addr, src));
        debug!("UDP socket {}: connected to {}", self.handle, remote_addr);
        Ok(())
    }

    fn send(&self, mut src: impl Read + IoBuf, options: SendOptions) -> AxResult<usize> {
        let (remote_addr, source_addr) = match options.to {
            Some(addr) => {
                let addr = IpEndpoint::from(addr.into_ip()?);
                let src = get_service()
                    .get_source_address(&addr.addr)
                    .ok_or(AxError::from(LinuxError::ENETUNREACH))?;
                let local = self.local_addr.read().clone();
                if let Some(local) = local
                    && !local.addr.is_unspecified()
                    && local.addr != src
                {
                    return Err(AxError::from(LinuxError::ENETUNREACH));
                }
                (addr, src)
            }
            None => self.remote_endpoint()?,
        };
        if remote_addr.port == 0 || remote_addr.addr.is_unspecified() {
            ax_bail!(InvalidInput, "invalid address");
        }

        let len = src.remaining();
        let max_payload = match remote_addr.addr {
            IpAddress::Ipv4(_) => u16::MAX as usize - 20 - 8,
            IpAddress::Ipv6(_) => u16::MAX as usize - 8,
        };
        if len > max_payload {
            return Err(AxError::from(LinuxError::EMSGSIZE));
        }

        // Copy the user payload before touching smoltcp's transmit queue so a
        // failing user read cannot leave a corrupt/zeroed datagram queued.
        const STACK_BUF: usize = 2048;
        let mut stack_buf = [0u8; STACK_BUF];
        let mut heap_buf = Vec::new();
        let data: &mut [u8] = if len <= STACK_BUF {
            &mut stack_buf[..len]
        } else {
            heap_buf
                .try_reserve_exact(len)
                .map_err(|_| AxError::NoMemory)?;
            heap_buf.resize(len, 0);
            &mut heap_buf[..len]
        };
        src.read_exact(data)?;

        if self.local_addr.read().is_none() {
            self.bind(SocketAddrEx::Ip(SocketAddr::new(
                IpAddr::V4(Ipv4Addr::UNSPECIFIED),
                0,
            )))?;
        }
        if self.general.dont_route()
            && get_service().route_uses_gateway(&remote_addr.addr)
        {
            return Err(AxError::from(LinuxError::ENETUNREACH));
        }
        let force_nonblock = options.flags.contains(SendFlags::DONTWAIT);
        let is_ipv4_loopback = matches!(
            remote_addr.addr,
            IpAddress::Ipv4(addr) if addr.is_loopback() && !addr.is_broadcast()
        );
        let delivered_directly = Cell::new(false);
        let result = self.general.send_poller_without_post_poll(
            self,
            force_nonblock,
            || {
                if crate::udp_rx_pressure()
                    && crate::loopback_udp_destination_congested(remote_addr)
                {
                    return Err(AxError::WouldBlock);
                }
                if is_ipv4_loopback
                    && matches!(
                        crate::deliver_loopback_udp4(
                            self.handle,
                            source_addr,
                            remote_addr,
                            data
                        )?,
                        crate::LoopbackDelivery::Delivered
                    )
                {
                    delivered_directly.set(true);
                    return Ok(len);
                }
                self.with_smol_socket(|socket| {
                    if !socket.is_open() {
                        // not connected
                        Err(ax_err_type!(NotConnected))
                    } else if !socket.can_send() {
                        Err(AxError::WouldBlock)
                    } else {
                        socket
                            .send_with(
                                len,
                                UdpMetadata {
                                    endpoint: remote_addr,
                                    local_address: Some(source_addr),
                                    meta: PacketMeta::default(),
                                },
                                |buf| {
                                    buf.copy_from_slice(data);
                                    len
                                },
                            )
                            .map_err(|e| match e {
                                smol::SendError::BufferFull => AxError::WouldBlock,
                                smol::SendError::Unaddressable => {
                                    ax_err_type!(ConnectionRefused, "unaddressable")
                                }
                            })
                    }
                })
            },
        )?;
        if !delivered_directly.get() {
            poll_interfaces();
        }
        Ok(result)
    }

    fn recv(&self, mut dst: impl Write, options: RecvOptions) -> AxResult<usize> {
        let mut remote_addr = options.from;
        let mut from_set = options.from_set;
        let flags = options.flags;
        let force_nonblock = flags.contains(RecvFlags::DONTWAIT);
        let shutdown_generation = self.rx_shutdown_generation.load(Ordering::Acquire);
        let mut check_pressure_release = false;

        let result = self.general.recv_poller_with(self, force_nonblock, || {
            // Snapshot the bound state before entering smoltcp/socket-set locks.
            let bound = self.local_addr.read().is_some();
            if self.rx_shutdown.load(Ordering::Acquire)
                || self.rx_shutdown_generation.load(Ordering::Acquire) != shutdown_generation
            {
                Ok(0)
            } else if !bound {
                Err(AxError::WouldBlock)
            } else {
                if let Some(result) = self.try_recv_zc_queue(
                    &mut dst,
                    &mut remote_addr,
                    &mut from_set,
                    flags,
                    &mut check_pressure_release,
                ) {
                    return result;
                }
                self.with_smol_socket(|socket| {
                    if !socket.is_open() {
                        // bound sockets can be closed by shutdown.
                        Err(ax_err_type!(NotConnected))
                    } else if !socket.can_recv() {
                        Err(AxError::WouldBlock)
                    } else {
                        let result = if flags.contains(RecvFlags::PEEK) {
                            socket.peek().map(|(data, meta)| (data, *meta))
                        } else {
                            socket.recv()
                        };
                        match result {
                            Ok((src, meta)) => {
                                if let Some(remote_addr) = remote_addr.as_mut() {
                                    **remote_addr = SocketAddrEx::Ip(meta.endpoint.into());
                                }

                                let src_len = src.len();
                                let write_result = dst.write(src);
                                // The src borrow ends here; check pressure even
                                // when copying to user space failed. Use the
                                // low watermark so a burst drains in batches
                                // before waking blocked senders.
                                if crate::udp_rx_pressure()
                                    && crate::udp_socket_pressure_released(socket)
                                {
                                    check_pressure_release = true;
                                }
                                let read = write_result?;
                                if read < src_len {
                                    warn!("UDP message truncated: {} -> {} bytes", src_len, read);
                                }
                                if let Some(from_set) = from_set.as_mut() {
                                    **from_set = true;
                                }
                                Ok(if flags.contains(RecvFlags::TRUNCATE) {
                                    src_len
                                } else {
                                    read
                                })
                            }
                            Err(smol::RecvError::Exhausted) => Err(AxError::WouldBlock),
                            Err(smol::RecvError::Truncated) => {
                                unreachable!("UDP socket recv never returns Err(Truncated)")
                            }
                        }
                    }
                })
            }
        });
        if check_pressure_release {
            crate::recompute_udp_rx_pressure(true);
        }
        result
    }
    fn local_addr(&self) -> AxResult<SocketAddrEx> {
        match self.local_addr.try_read() {
            Some(addr) => addr
                .map(Into::into)
                .map(SocketAddrEx::Ip)
                .ok_or(AxError::NotConnected),
            None => Err(AxError::NotConnected),
        }
    }

    fn peer_addr(&self) -> AxResult<SocketAddrEx> {
        self.remote_endpoint()
            .map(|it| it.0.into())
            .map(SocketAddrEx::Ip)
    }

    fn shutdown(&self, how: Shutdown) -> AxResult {
        // Snapshot bound/shutdown state without holding a spin lock across
        // poll_interfaces() or smoltcp close(), which can wake/preempt tasks.
        let bound = self.local_addr.read().is_some();
        if !bound {
            let wake_rx = how.has_read();
            if wake_rx {
                let _guard = self.local_addr.write();
                self.rx_shutdown.store(true, Ordering::Release);
                self.rx_shutdown_generation.fetch_add(1, Ordering::AcqRel);
            }
            if wake_rx {
                self.poll_rx_shutdown.wake();
            }
            return Err(AxError::NotConnected);
        }

        poll_interfaces();
        self.with_smol_socket(|socket| {
            debug!("UDP socket {}: shutting down", self.handle);
            socket.close();
        });
        crate::recompute_udp_rx_pressure(true);
        Ok(())
    }
}

impl Pollable for UdpSocket {
    fn poll(&self) -> IoEvents {
        if axtask::future::take_deferred_wake() {
            poll_interfaces();
        }
        let bound = self.local_addr.read().is_some();
        if !bound {
            return if self.rx_shutdown.load(Ordering::Acquire) {
                IoEvents::IN
            } else {
                IoEvents::empty()
            };
        }
        let rx_shutdown = self.rx_shutdown.load(Ordering::Acquire);

        let mut events = IoEvents::empty();
        let zc_readable = self.zc_queue.has_packets();
        self.with_smol_socket(|socket| {
            events.set(IoEvents::IN, rx_shutdown || zc_readable || socket.can_recv());
            events.set(IoEvents::OUT, socket.can_send());
        });
        events
    }
    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        if events.intersects(IoEvents::IN | IoEvents::OUT) {
            self.with_smol_socket(|socket| {
                // WakerRegistration consumes its waker on wake, so re-arm the
                // fixed socket-set waker on every poll registration.
                if events.contains(IoEvents::IN) {
                    socket.register_recv_waker(&self.smol_waker);
                }
                if events.contains(IoEvents::OUT) {
                    socket.register_send_waker(&self.smol_waker);
                }
            });
            self.waiters.register(context.waker());
            if events.contains(IoEvents::IN) {
                self.zc_queue.waiters.register(context.waker());
            }
            self.general.register_device_waker(context.waker());
            if events.contains(IoEvents::OUT) {
                crate::register_udp_pressure_waker(context.waker());
            }
        }
        if events.contains(IoEvents::IN) {
            self.poll_rx_shutdown.register(context.waker());
        }
    }

    fn unregister(&self, waker: &Waker, events: IoEvents) {
        if events.intersects(IoEvents::IN | IoEvents::OUT) {
            self.waiters.unregister(waker);
            if events.contains(IoEvents::IN) {
                self.zc_queue.waiters.unregister(waker);
            }
            self.general.unregister_device_waker(waker);
            if events.contains(IoEvents::OUT) {
                crate::unregister_udp_pressure_waker(waker);
            }
        }
        if events.contains(IoEvents::IN) {
            self.poll_rx_shutdown.unregister(waker);
        }
    }
}

impl Drop for UdpSocket {
    fn drop(&mut self) {
        self.shutdown(Shutdown::Both).ok();
        loopback_udp::unregister_queue(self.handle);
        crate::remove_socket(self.handle);
        crate::recompute_udp_rx_pressure(true);
    }
}

fn get_ephemeral_port() -> AxResult<u16> {
    const PORT_START: u16 = 0xc000;
    const PORT_END: u16 = 0xffff;
    static CURR: Mutex<u16> = Mutex::new(PORT_START);
    let mut curr = CURR.lock();

    let port = *curr;
    if *curr == PORT_END {
        *curr = PORT_START;
    } else {
        *curr += 1;
    }
    Ok(port)
}
