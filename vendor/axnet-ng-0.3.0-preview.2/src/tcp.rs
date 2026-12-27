// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::sync::Arc;
use core::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::atomic::{AtomicBool, Ordering},
    task::{Context, Waker},
};

use axerrno::{AxError, AxResult, LinuxError, ax_bail, ax_err_type};
use axio::prelude::*;
use axpoll::{IoEvents, PollSet, Pollable};
use axsync::Mutex;
use spin::RwLock;
use smoltcp::{
    iface::SocketHandle,
    socket::tcp as smol,
    time::Duration,
    wire::{IpEndpoint, IpListenEndpoint},
};

use crate::{
    LISTEN_TABLE, RecvFlags, RecvOptions, SOCKET_SET, SendFlags, SendOptions, Shutdown, Socket, SocketAddrEx,
    SocketOps, check_local_ip,
    consts::{MAX_SOCK_BUF, TCP_RX_BUF_LEN, TCP_TX_BUF_LEN},
    general::GeneralOptions,
    get_service,
    loopback_tcp::{self, LoopbackAttach},
    options::{Configurable, GetSocketOption, SetSocketOption},
    poll_interfaces,
    service::MulticastSocketKind,
    state::*,
};

pub(crate) fn new_tcp_socket() -> smol::Socket<'static> {
    smol::Socket::new(
        smol::SocketBuffer::new(crate::pool::take_rx_buffer(TCP_RX_BUF_LEN)),
        smol::SocketBuffer::new(crate::pool::take_tx_buffer(TCP_TX_BUF_LEN)),
    )
}

/// A TCP socket that provides POSIX-like APIs.
pub struct TcpSocket {
    state: StateLock,
    handle: SocketHandle,

    general: GeneralOptions,
    multicast_all: AtomicBool,
    rx_closed: AtomicBool,
    poll_rx_closed: PollSet,
    /// Multiple poll/select/epoll waiters for this socket. smoltcp's single
    /// rx/tx waker registration points to this set via a fixed Waker.
    waiters: Arc<PollSet>,
    smol_waker: Waker,
    /// Direct loopback stream transport, installed once both local endpoints
    /// are ESTABLISHED. Non-loopback sockets leave this `None`.
    loopback: RwLock<Option<Arc<LoopbackAttach>>>,
}

unsafe impl Sync for TcpSocket {}

impl TcpSocket {
    /// Creates a new TCP socket.
    pub fn new() -> Self {
        let waiters = Arc::new(PollSet::new());
        let smol_waker = Waker::from(waiters.clone());
        let mut socket = new_tcp_socket();
        socket.register_recv_waker(&smol_waker);
        socket.register_send_waker(&smol_waker);
        Self {
            state: StateLock::new(State::Idle),
            handle: SOCKET_SET.add(socket),

            general: GeneralOptions::new(),
            multicast_all: AtomicBool::new(true),
            rx_closed: AtomicBool::new(false),
            poll_rx_closed: PollSet::new(),
            waiters,
            smol_waker,
            loopback: RwLock::new(None),
        }
    }

    /// Creates a new TCP socket that is already connected.
    fn new_connected(handle: SocketHandle) -> Self {
        let waiters = Arc::new(PollSet::new());
        let smol_waker = Waker::from(waiters.clone());
        let result = Self {
            state: StateLock::new(State::Connected),
            handle,

            general: GeneralOptions::new(),
            rx_closed: AtomicBool::new(false),
            multicast_all: AtomicBool::new(true),
            poll_rx_closed: PollSet::new(),
            waiters,
            smol_waker,
            loopback: RwLock::new(None),
        };
        result.with_smol_socket(|socket| {
            socket.register_recv_waker(&result.smol_waker);
            socket.register_send_waker(&result.smol_waker);
        });
        let endpoint = result.with_smol_socket(|socket| socket.get_bound_endpoint());
        result
            .general
            .set_device_mask(get_service().device_mask_for(&endpoint));
        result.try_attach_loopback();
        result
    }

    #[inline]
    fn loopback_attach(&self) -> Option<Arc<LoopbackAttach>> {
        self.loopback.read().clone()
    }

    fn try_attach_loopback(&self) {
        if self.loopback.read().is_some() {
            return;
        }
        if let Some(attach) = loopback_tcp::attach(self.handle) {
            *self.loopback.write() = Some(attach);
        }
    }

    /// Whether a page-pinned zero-copy send can be used on this socket.
    #[inline]
    pub fn zc_send_supported(&self) -> bool {
        self.loopback_attach().is_some()
    }

    /// Whether a page-pinned zero-copy receive can be used on this socket.
    #[inline]
    pub fn zc_recv_supported(&self) -> bool {
        self.loopback_attach().is_some()
    }

    /// Try to queue already pinned full pages on the loopback transport.
    /// `Ok(false)` requests the ordinary copied path.
    pub fn send_zc(&self, segs: &[crate::ZcSeg], flags: SendFlags) -> AxResult<bool> {
        let Some(attach) = self.loopback_attach() else {
            return Ok(false);
        };
        if self.state() != State::Connected {
            return Err(AxError::NotConnected);
        }
        let force_nonblock = flags.contains(SendFlags::DONTWAIT);
        match attach.enqueue_zc(segs) {
            Ok(queued) => return Ok(queued),
            Err(err) if err == AxError::WouldBlock && !force_nonblock => {}
            Err(err) => return Err(err),
        }
        self.general.send_poller_without_post_poll(self, force_nonblock, || {
            attach.enqueue_zc(segs)
        })
    }

    /// Wait until the receive ring can supply full zero-copy pages or another
    /// path (inline bytes, EOF, partial front) must handle this read.
    pub fn wait_zc_ready(&self) -> AxResult<bool> {
        if self.rx_closed.load(Ordering::Acquire) {
            return Err(AxError::NotConnected);
        }
        let Some(attach) = self.loopback_attach() else {
            return Ok(false);
        };
        self.general.recv_poller_with(self, false, || {
            if self.rx_closed.load(Ordering::Acquire) {
                return Err(AxError::NotConnected);
            }
            attach.zc_ready()
        })
    }

    /// Pop ready full pages from the receive ring without releasing their
    /// pinned references. Returns `None` if the ring is not ready.
    #[inline]
    pub fn try_pop_zc_ready(&self, out: &mut [crate::ZcSeg]) -> Option<usize> {
        self.loopback_attach()?.try_pop_zc_ready(out)
    }
}

impl Default for TcpSocket {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConnectProgress {
    Pending,
    Connected,
    Failed,
}

fn connect_progress(state: smol::State) -> ConnectProgress {
    match state {
        smol::State::SynSent | smol::State::SynReceived => ConnectProgress::Pending,
        smol::State::Closed | smol::State::Listen => ConnectProgress::Failed,
        smol::State::Established
        | smol::State::FinWait1
        | smol::State::FinWait2
        | smol::State::CloseWait
        | smol::State::Closing
        | smol::State::LastAck
        | smol::State::TimeWait => ConnectProgress::Connected,
    }
}

/// Private methods
impl TcpSocket {
    fn state(&self) -> State {
        self.state.get()
    }

    #[inline]
    fn is_listening(&self) -> bool {
        self.state() == State::Listening
    }

    fn with_smol_socket<R>(&self, f: impl FnOnce(&mut smol::Socket) -> R) -> R {
        SOCKET_SET.with_socket_mut::<smol::Socket, _, _>(self.handle, f)
    }

    fn bound_endpoint(&self) -> AxResult<IpListenEndpoint> {
        let endpoint = self.with_smol_socket(|socket| socket.get_bound_endpoint());
        if endpoint.port == 0 {
            ax_bail!(InvalidInput, "not bound");
        }
        Ok(endpoint)
    }

    fn poll_connect(&self) -> IoEvents {
        let mut events = IoEvents::empty();
        let writable = self.with_smol_socket(|socket| match connect_progress(socket.state()) {
            ConnectProgress::Pending => false,
            ConnectProgress::Failed => {
                self.state.set(State::Closed);
                true
            }
            ConnectProgress::Connected => {
                self.state.set(State::Connected);
                debug!(
                    "TCP socket {}: connected to {}",
                    self.handle,
                    socket.remote_endpoint().unwrap(),
                );
                true
            }
        });

        events.set(IoEvents::OUT, writable);
        events
    }

    fn poll_stream(&self) -> IoEvents {
        if let Some(attach) = self.loopback_attach() {
            let state_closed = self.state() == State::Closed;
            let (readable, writable, _peer_closed) =
                attach.poll_state(self.rx_closed.load(Ordering::Acquire), state_closed);
            let mut events = IoEvents::empty();
            events.set(IoEvents::IN, readable);
            events.set(IoEvents::OUT, writable);
            return events;
        }
        let mut events = IoEvents::empty();
        self.with_smol_socket(|socket| {
            events.set(
                IoEvents::IN,
                !self.rx_closed.load(Ordering::Acquire)
                    && (!socket.may_recv() || socket.can_recv()),
            );
            events.set(IoEvents::OUT, !socket.may_send() || socket.can_send());
        });
        events
    }

    fn poll_listener(&self) -> IoEvents {
        let mut events = IoEvents::empty();
        events.set(
            IoEvents::IN,
            LISTEN_TABLE
                .can_accept(self.bound_endpoint().unwrap().port)
                .unwrap(),
        );
        events
    }
}

impl Configurable for TcpSocket {
    fn get_option_inner(&self, option: &mut GetSocketOption) -> AxResult<bool> {
        use GetSocketOption as O;

        match option {
            O::SendBuffer(size) | O::SendBufferForce(size) => {
                **size = self.with_smol_socket(|socket| socket.send_capacity());
                return Ok(true);
            }
            O::ReceiveBuffer(size) | O::ReceiveBufferForce(size) => {
                **size = self.with_smol_socket(|socket| socket.recv_capacity());
                return Ok(true);
            }
            _ => {}
        }
        if self.general.get_option_inner(option)? {
            return Ok(true);
        }

        match option {
            O::NoDelay(no_delay) => {
                **no_delay = self.with_smol_socket(|socket| !socket.nagle_enabled());
            }
            O::KeepAlive(keep_alive) => {
                **keep_alive = self.with_smol_socket(|socket| socket.keep_alive().is_some());
            }
            O::MulticastAll(enabled) => {
                **enabled = self.multicast_all.load(Ordering::Relaxed);
            }
            O::MaxSegment(max_segment) => {
                // Report the loopback MTU-derived MSS used by Linux on lo;
                // iperf3 derives its default UDP datagram size from this.
                **max_segment = self.with_smol_socket(|socket| {
                    socket
                        .remote_endpoint()
                        .is_some_and(|ep| ep.addr.is_loopback())
                        .then_some(32768)
                        .unwrap_or(1460)
                });
            }
            O::TcpInfo(_) => {
                // TODO(mivik): implement TCP_INFO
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
                    .clamp(TCP_TX_BUF_LEN, MAX_SOCK_BUF);
                self.with_smol_socket(|socket| socket.set_tx_buffer_size(effective))
                    .map_err(|_| AxError::NoMemory)?;
                let _ = self
                    .general
                    .set_option_inner(SetSocketOption::SendBufferForce(&effective));
                return Ok(true);
            }
            O::ReceiveBuffer(size) | O::ReceiveBufferForce(size) => {
                let effective = (*size)
                    .saturating_mul(2)
                    .clamp(TCP_RX_BUF_LEN, MAX_SOCK_BUF);
                self.with_smol_socket(|socket| socket.set_rx_buffer_size(effective))
                    .map_err(|_| AxError::NoMemory)?;
                let _ = self
                    .general
                    .set_option_inner(SetSocketOption::ReceiveBufferForce(&effective));
                return Ok(true);
            }
            _ => {}
        }
        if self.general.set_option_inner(option)? {
            return Ok(true);
        }

        match option {
            O::NoDelay(no_delay) => {
                self.with_smol_socket(|socket| {
                    socket.set_nagle_enabled(!no_delay);
                });
            }
            O::KeepAlive(keep_alive) => {
                self.with_smol_socket(|socket| {
                    socket.set_keep_alive(keep_alive.then(|| Duration::from_secs(75)));
                });
            }
            O::MulticastAll(enabled) => {
                self.multicast_all.store(*enabled, Ordering::Relaxed);
            }
            O::JoinMulticastGroup(group) => {
                get_service().join_multicast_group(self.handle, *group, MulticastSocketKind::Tcp)?
            }
            O::LeaveMulticastGroup(group) => get_service().leave_multicast_group(
                self.handle,
                *group,
                MulticastSocketKind::Tcp,
            )?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}
impl SocketOps for TcpSocket {
    fn bind(&self, local_addr: SocketAddrEx) -> AxResult {
        let mut local_addr = local_addr.into_ip()?;
        if !local_addr.ip().is_unspecified() {
            check_local_ip(local_addr.ip().into())?;
        }
        self.state
            .lock(State::Idle)
            .map_err(|_| ax_err_type!(InvalidInput, "already bound"))?
            .transit(State::Idle, || {
                // TODO: check addr is available
                if local_addr.port() == 0 {
                    local_addr.set_port(get_ephemeral_port()?);
                }
                if !self.general.reuse_address() {
                    SOCKET_SET.bind_check(local_addr.ip().into(), local_addr.port())?;
                }

                let endpoint = IpListenEndpoint {
                    addr: if local_addr.ip().is_unspecified() {
                        None
                    } else {
                        Some(local_addr.ip().into())
                    },
                    port: local_addr.port(),
                };
                self.with_smol_socket(|socket| {
                    if socket.get_bound_endpoint().port != 0 {
                        return Err(AxError::InvalidInput);
                    }
                    socket.set_bound_endpoint(endpoint);
                    Ok(())
                })?;
                self.general
                    .set_device_mask(get_service().device_mask_for(&endpoint));
                debug!("TCP socket {}: binding to {}", self.handle, local_addr);
                Ok(())
            })
    }

    fn connect(&self, remote_addr: SocketAddrEx) -> AxResult {
        let mut remote_addr = remote_addr.into_ip()?;
        self.state
            .lock(State::Idle)
            .map_err(|state| {
                if state == State::Connecting {
                    AxError::InProgress
                } else {
                    // TODO(mivik): error code
                    ax_err_type!(AlreadyConnected)
                }
            })?
            .transit(State::Connecting, || {
                // TODO: check remote addr unreachable
                // let (bound_endpoint, remote_endpoint) = self.get_endpoint_pair(remote_addr)?;
                let mut bound_endpoint =
                    self.with_smol_socket(|socket| socket.get_bound_endpoint());
                if let SocketAddr::V4(addr) = &mut remote_addr {
                    if addr.ip().is_unspecified() {
                        let target = match bound_endpoint.addr.map(IpAddr::from) {
                            Some(IpAddr::V4(source)) => source,
                            _ => Ipv4Addr::LOCALHOST,
                        };
                        addr.set_ip(target);
                    }
                }
                let remote_endpoint = IpEndpoint::from(remote_addr);
                let mut service = get_service();
                let route_src = service
                    .get_source_address(&remote_endpoint.addr)
                    .ok_or(AxError::from(LinuxError::ENETUNREACH))?;
                match bound_endpoint.addr {
                    Some(bound) if bound != route_src => {
                        return Err(AxError::from(LinuxError::ENETUNREACH));
                    }
                    Some(_) => {}
                    None => bound_endpoint.addr = Some(route_src),
                }
                if bound_endpoint.port == 0 {
                    bound_endpoint.port = get_ephemeral_port()?;
                }
                info!(
                    "TCP connection from {} to {}",
                    bound_endpoint, remote_endpoint
                );

                if self.general.dont_route()
                    && service.route_uses_gateway(&remote_endpoint.addr)
                {
                    return Err(AxError::from(LinuxError::ENETUNREACH));
                }
                let device_mask = service.device_mask_for(&bound_endpoint);
                self.with_smol_socket(|socket| {
                    socket.set_bound_endpoint(bound_endpoint);
                    self.general.set_device_mask(device_mask);
                    socket
                        .connect(service.iface.context(), remote_endpoint, bound_endpoint)
                        .map_err(|e| match e {
                            smol::ConnectError::InvalidState => {
                                ax_err_type!(AlreadyConnected)
                            }
                            smol::ConnectError::Unaddressable => {
                                ax_err_type!(ConnectionRefused, "unaddressable")
                            }
                        })?;
                    Ok(())
                })
            })?;

        // Here our state must be `CONNECTING`, and only one thread can run here.
        let result = self.general.send_poller(self, || {
            let events = self.poll_connect();
            if !events.contains(IoEvents::OUT) {
                Err(AxError::WouldBlock)
            } else if self.state() == State::Connected {
                Ok(())
            } else {
                Err(ax_err_type!(ConnectionRefused, "connection refused"))
            }
        });
        if result.is_ok() {
            self.try_attach_loopback();
        }
        result
    }

    fn listen(&self) -> AxResult {
        if let Ok(guard) = self.state.lock(State::Idle) {
            guard.transit(State::Listening, || {
                let bound_endpoint = self.with_smol_socket(|socket| socket.get_bound_endpoint());
                LISTEN_TABLE.listen(bound_endpoint)?;
                debug!("listening on {}", bound_endpoint);
                Ok(())
            })?;
        } else {
            // ignore simultaneous `listen`s.
        }
        Ok(())
    }

    fn accept(&self) -> AxResult<Socket> {
        if !self.is_listening() {
            ax_bail!(InvalidInput, "not listening");
        }

        let bound_port = self.bound_endpoint()?.port;
        self.general.recv_poller(self, || {
            LISTEN_TABLE.accept(bound_port).map(|handle| {
                let socket = TcpSocket::new_connected(handle);
                debug!(
                    "accepted connection from {}, {}",
                    handle,
                    socket.with_smol_socket(|socket| socket.remote_endpoint().unwrap())
                );
                Socket::Tcp(socket)
            })
        })
    }

    fn send(&self, mut src: impl Read + IoBuf, options: SendOptions) -> AxResult<usize> {
        let force_nonblock = options.flags.contains(SendFlags::DONTWAIT);
        if let Some(attach) = self.loopback_attach() {
            if self.state() != State::Connected {
                return Err(AxError::NotConnected);
            }
            return self.general.send_poller_without_post_poll(self, force_nonblock, || {
                attach.send(&mut src)
            });
        }
        // SAFETY: `self.handle` should be initialized in a connected socket.
        self.general.send_poller_with(self, force_nonblock, || {
            self.with_smol_socket(|socket| {
                if !socket.is_active() {
                    Err(AxError::NotConnected)
                } else if !socket.can_send() {
                    Err(AxError::WouldBlock)
                } else {
                    // connected, and the tx buffer is not full
                    let len = socket
                        .send(|buffer| {
                            let result = src.read(buffer);
                            let len = result.unwrap_or(0);
                            (len, result)
                        })
                        .map_err(|_| ax_err_type!(NotConnected, "not connected?"))??;
                    Ok(len)
                }
            })
        })
    }

    fn recv(&self, mut dst: impl Write + IoBufMut, options: RecvOptions<'_>) -> AxResult<usize> {
        if self.rx_closed.load(Ordering::Acquire) {
            return Err(AxError::NotConnected);
        }
        let force_nonblock = options.flags.contains(RecvFlags::DONTWAIT);
        if let Some(attach) = self.loopback_attach() {
            let peek = options.flags.contains(RecvFlags::PEEK);
            return self.general.recv_poller_with(self, force_nonblock, || {
                if self.rx_closed.load(Ordering::Acquire) {
                    return Err(AxError::NotConnected);
                }
                attach.recv(peek, &mut dst)
            });
        }
        let connected = self.state() == State::Connected;
        self.general.recv_poller_with(self, force_nonblock, || {
            self.with_smol_socket(|socket| {
                let recv_queue = socket.recv_queue();
                // A closed TCP socket can still hold unread data; drain it before
                // treating the inactive state as EOF or NotConnected.
                if recv_queue > 0 && options.flags.contains(RecvFlags::PEEK) {
                    dst.write(
                        socket
                            .peek(dst.remaining_mut())
                            .map_err(|_| ax_err_type!(NotConnected, "not connected?"))?,
                    )
                } else if recv_queue > 0 {
                    socket
                        .recv(|buf| {
                            let result = dst.write(buf);
                            let len = result.unwrap_or(0);
                            (len, result)
                        })
                        .map_err(|_| ax_err_type!(NotConnected, "not connected?"))?
                } else if !socket.may_recv() {
                    if socket.is_active() || connected {
                        Ok(0)
                    } else {
                        Err(AxError::NotConnected)
                    }
                } else {
                    Err(AxError::WouldBlock)
                }
            })
        })
    }

    fn local_addr(&self) -> AxResult<SocketAddrEx> {
        self.with_smol_socket(|socket| {
            let endpoint = socket.get_bound_endpoint();
            Ok(SocketAddrEx::Ip(SocketAddr::new(
                endpoint
                    .addr
                    .map_or_else(|| Ipv4Addr::UNSPECIFIED.into(), Into::into),
                endpoint.port,
            )))
        })
    }

    fn peer_addr(&self) -> AxResult<SocketAddrEx> {
        self.with_smol_socket(|socket| {
            Ok(SocketAddrEx::Ip(
                socket
                    .remote_endpoint()
                    .ok_or(AxError::NotConnected)?
                    .into(),
            ))
        })
    }

    fn shutdown(&self, how: Shutdown) -> AxResult {
        // TODO(mivik): shutdown
        if let Some(attach) = self.loopback_attach() {
            if how.has_read() {
                self.rx_closed.store(true, Ordering::Release);
                attach.shutdown_read();
                self.poll_rx_closed.wake();
            }
            if let Ok(guard) = self.state.lock(State::Connected) {
                guard.transit(State::Closed, || {
                    if how.has_write() {
                        attach.shutdown_write();
                    }
                    Ok(())
                })?;
            }
        } else {
        if how.has_read() {
            self.rx_closed.store(true, Ordering::Release);
            self.poll_rx_closed.wake();
        }

        // stream
        if let Ok(guard) = self.state.lock(State::Connected) {
            guard.transit(State::Closed, || {
                if how.has_write() {
                    self.with_smol_socket(|socket| {
                        debug!("TCP socket {}: shutting down", self.handle);
                        socket.close();
                    });
                }
                poll_interfaces();
                Ok(())
            })?;
        }
        }

        // listener
        if let Ok(guard) = self.state.lock(State::Listening) {
            guard.transit(State::Closed, || {
                LISTEN_TABLE.unlisten(self.bound_endpoint()?.port);
                poll_interfaces();
                Ok(())
            })?;
        }

        // ignore for other states
        Ok(())
    }
}

impl Pollable for TcpSocket {
    fn poll(&self) -> IoEvents {
        if axtask::future::take_deferred_wake() {
            poll_interfaces();
        }
        let mut events = match self.state() {
            State::Connecting => self.poll_connect(),
            State::Connected | State::Idle | State::Closed => self.poll_stream(),
            State::Listening => self.poll_listener(),
            State::Busy => IoEvents::empty(),
        };
        events.set(IoEvents::RDHUP, self.rx_closed.load(Ordering::Acquire));
        events
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        if let Some(attach) = self.loopback_attach() {
            attach.register(context.waker(), events);
            self.waiters.register(context.waker());
            if events.contains(IoEvents::RDHUP) {
                self.poll_rx_closed.register(context.waker());
            }
            return;
        }
        if events.intersects(IoEvents::IN | IoEvents::OUT | IoEvents::RDHUP) {
            let state = self.state();
            self.with_smol_socket(|socket| {
                // WakerRegistration consumes its waker on wake, so re-arm the
                // fixed socket-set waker on every poll registration.
                if events.intersects(IoEvents::IN | IoEvents::RDHUP) {
                    socket.register_recv_waker(&self.smol_waker);
                }
                if events.contains(IoEvents::OUT) {
                    socket.register_send_waker(&self.smol_waker);
                }
            });
            self.waiters.register(context.waker());
            if state == State::Listening && events.contains(IoEvents::IN) {
                LISTEN_TABLE.register_accept_waker(context.waker());
            }
            self.general.register_io_waker(context.waker());
        }
        if events.contains(IoEvents::RDHUP) {
            self.poll_rx_closed.register(context.waker());
        }
    }

    fn unregister(&self, waker: &Waker, events: IoEvents) {
        if let Some(attach) = self.loopback_attach() {
            attach.unregister(waker, events);
            self.waiters.unregister(waker);
            if events.contains(IoEvents::RDHUP) {
                self.poll_rx_closed.unregister(waker);
            }
            return;
        }
        if events.intersects(IoEvents::IN | IoEvents::OUT | IoEvents::RDHUP) {
            self.waiters.unregister(waker);
            if events.contains(IoEvents::IN) {
                // State may have transitioned from Listening to Closed before
                // cleanup; always remove from the global accept set (no-op if
                // this wait was not an accept waiter).
                LISTEN_TABLE.unregister_accept_waker(waker);
            }
            self.general.unregister_io_waker(waker);
        }
        if events.contains(IoEvents::RDHUP) {
            self.poll_rx_closed.unregister(waker);
        }
    }
}

impl Drop for TcpSocket {
    fn drop(&mut self) {
        if let Err(err) = self.shutdown(Shutdown::Both) {
            warn!("TCP socket {}: shutdown failed: {}", self.handle, err);
        }
        if let Some(attach) = self.loopback_attach() {
            attach.close();
            loopback_tcp::detach(self.handle);
        }
        crate::remove_socket(self.handle);

        // This is crucial for the close messages to be sent.
        poll_interfaces();
    }
}

fn get_ephemeral_port() -> AxResult<u16> {
    const PORT_START: u16 = 0xc000;
    const PORT_END: u16 = 0xffff;
    static CURR: Mutex<u16> = Mutex::new(PORT_START);

    let mut curr = CURR.lock();
    let mut tries = 0;
    // TODO: more robust
    while tries <= PORT_END - PORT_START {
        let port = *curr;
        if *curr == PORT_END {
            *curr = PORT_START;
        } else {
            *curr += 1;
        }
        if LISTEN_TABLE.can_listen(port) {
            return Ok(port);
        }
        tries += 1;
    }
    ax_bail!(AddrInUse, "no available ports");
}
#[cfg(test)]
mod tests {
    use super::{ConnectProgress, connect_progress};

    #[test]
    fn simultaneous_open_waits_for_the_final_ack() {
        assert_eq!(
            connect_progress(smoltcp::socket::tcp::State::SynReceived),
            ConnectProgress::Pending
        );
        assert_eq!(
            connect_progress(smoltcp::socket::tcp::State::CloseWait),
            ConnectProgress::Connected
        );
    }
}
