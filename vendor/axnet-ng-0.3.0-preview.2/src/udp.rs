use alloc::{sync::Arc, vec, vec::Vec};
use core::{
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
    check_local_ip,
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
        self.general.send_poller_with(self, force_nonblock, || {
            if crate::udp_rx_pressure()
                && crate::loopback_udp_destination_congested(remote_addr)
            {
                return Err(AxError::WouldBlock);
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
        })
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
                                // when copying to user space failed.
                                if crate::udp_rx_pressure()
                                    && !crate::udp_socket_pressured(socket)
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
        poll_interfaces();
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
        self.with_smol_socket(|socket| {
            events.set(IoEvents::IN, rx_shutdown || socket.can_recv());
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
