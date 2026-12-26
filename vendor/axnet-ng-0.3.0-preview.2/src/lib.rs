// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
//! [ArceOS](https://github.com/rcore-os/arceos) network module.
//!
//! It provides unified networking primitives for TCP/UDP communication
//! using various underlying network stacks. Currently, only [smoltcp] is
//! supported.
//!
//! # Organization
//!
//! - [`tcp::TcpSocket`]: A TCP socket that provides POSIX-like APIs.
//! - [`udp::UdpSocket`]: A UDP socket that provides POSIX-like APIs.
//!
//! [smoltcp]: https://github.com/smoltcp-rs/smoltcp

#![no_std]

#[macro_use]
extern crate log;
extern crate alloc;

mod consts;
mod device;
mod general;
mod listen_table;
mod loopback_tcp;
mod loopback_udp;
/// Socket option types and the [`Configurable`](options::Configurable) trait.
pub mod options;
mod pool;
/// IPv6 raw sockets.
pub mod raw;
mod router;
mod service;
mod socket;
pub(crate) mod state;
/// TCP socket implementation.
pub mod tcp;
/// UDP socket implementation.
pub mod udp;
/// Unix domain socket implementation.
pub mod unix;
/// Vsock socket implementation.
#[cfg(feature = "vsock")]
pub mod vsock;
mod wrapper;

use alloc::{borrow::ToOwned, boxed::Box};

use axdriver::{AxDeviceContainer, prelude::*};
use axerrno::{AxError, AxResult, LinuxError};
use axsync::Mutex;
use smoltcp::wire::{EthernetAddress, IpAddress, Ipv4Address, Ipv4Cidr};
use spin::{Lazy, Once};

pub use self::socket::*;

/// A page-aligned user frame pinned for zero-copy loopback transfers.
/// `pa` is the physical page base; `off`/`len` describe the live byte span.
#[derive(Clone, Copy, Debug, Default)]
pub struct ZcSeg {
    pub pa: usize,
    pub off: u32,
    pub len: u32,
}

static ZC_RELEASE_HOOK: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);

/// Install the kernel-owned hook that drops one pinned frame reference.
pub fn set_zc_release_hook(hook: fn(usize)) {
    ZC_RELEASE_HOOK.store(hook as usize, core::sync::atomic::Ordering::Release);
}

pub(crate) fn release_zc_page(pa: usize) {
    let hook = ZC_RELEASE_HOOK.load(core::sync::atomic::Ordering::Acquire);
    if hook != 0 {
        // SAFETY: the kernel installs only a `fn(usize)` hook before any
        // loopback zero-copy transaction can be created.
        let hook: fn(usize) = unsafe { core::mem::transmute(hook) };
        hook(pa);
    }
}

pub(crate) fn release_zc_pages(segs: &[ZcSeg]) {
    for seg in segs {
        release_zc_page(seg.pa);
    }
}
use self::{
    consts::{GATEWAY, IP, IP_PREFIX},
    device::{EthernetDevice, LoopbackDevice},
    listen_table::ListenTable,
    router::{Router, Rule},
    service::Service,
    wrapper::SocketSetWrapper,
};

static LISTEN_TABLE: Lazy<ListenTable> = Lazy::new(ListenTable::new);
static SOCKET_SET: Lazy<SocketSetWrapper> = Lazy::new(SocketSetWrapper::new);

static SERVICE: Once<Mutex<Service>> = Once::new();

// Nested network locks must be taken in this order: service, socket set,
// then listener entry. RX processing acquires all three in that order.
fn get_service() -> axsync::MutexGuard<'static, Service> {
    SERVICE
        .get()
        .expect("Network service not initialized")
        .lock()
}
/// Remove a socket while holding the service lock through membership cleanup and handle release.
///
/// Multicast option changes take locks in service-then-socket-set order. Keeping the service lock
/// until the socket-set slot is removed prevents a newly allocated socket from reusing the handle
/// before stale memberships are cleared.
pub(crate) fn remove_socket(handle: smoltcp::iface::SocketHandle) {
    let mut service = get_service();
    service.release_multicast_memberships(handle);
    SOCKET_SET.remove(handle);
}

pub(crate) fn check_local_ip(addr: IpAddress) -> AxResult<()> {
    if get_service()
        .iface
        .ip_addrs()
        .iter()
        .any(|cidr| cidr.address() == addr)
    {
        Ok(())
    } else {
        Err(AxError::from(LinuxError::EADDRNOTAVAIL))
    }
}

/// Initializes the network subsystem by NIC devices.
pub fn init_network(mut net_devs: AxDeviceContainer<AxNetDevice>) {
    info!("Initialize network subsystem...");

    let mut router = Router::new();
    let lo_dev = router.add_device(Box::new(LoopbackDevice::new()));

    let lo_ip = Ipv4Cidr::new(Ipv4Address::new(127, 0, 0, 1), 8);
    router.add_rule(Rule::new(
        lo_ip.into(),
        None,
        lo_dev,
        lo_ip.address().into(),
    ));

    let lo6 = smoltcp::wire::Ipv6Address::LOCALHOST;
    router.add_rule(Rule::new(
        smoltcp::wire::Ipv6Cidr::new(lo6, 128).into(),
        None,
        lo_dev,
        lo6.into(),
    ));

    let eth0_ip = if let Some(dev) = net_devs.take_one() {
        info!("  use NIC 0: {:?}", dev.device_name());

        let eth0_address = EthernetAddress(dev.mac_address().0);
        let eth0_ip = Ipv4Cidr::new(IP.parse().expect("Invalid IPv4 address"), IP_PREFIX);

        let eth0_dev = router.add_device(Box::new(EthernetDevice::new(
            "eth0".to_owned(),
            dev,
            eth0_ip,
        )));

        router.add_rule(Rule::new(
            eth0_ip.into(),
            None,
            eth0_dev,
            eth0_ip.address().into(),
        ));
        router.add_rule(Rule::new(
            Ipv4Cidr::new(Ipv4Address::UNSPECIFIED, 0).into(),
            Some(GATEWAY.parse().expect("Invalid gateway address")),
            eth0_dev,
            eth0_ip.address().into(),
        ));

        info!("eth0:");
        info!("  mac:  {}", eth0_address);
        info!("  ip:   {}", eth0_ip);

        Some(eth0_ip)
    } else {
        warn!("  No network device found!");
        None
    };

    for dev in &router.devices {
        info!("Device: {}", dev.name());
    }

    let mut service = Service::new(router);
    service.iface.update_ip_addrs(|ip_addrs| {
        ip_addrs.push(lo_ip.into()).unwrap();
        if let Some(eth0_ip) = eth0_ip {
            ip_addrs.push(eth0_ip.into()).unwrap();
        }
    });
    SERVICE.call_once(|| Mutex::new(service));
    axtask::future::set_deferred_wake_handler(poll_interfaces);
}

/// Init vsock subsystem by vsock devices.
#[cfg(feature = "vsock")]
pub fn init_vsock(mut vsock_devs: AxDeviceContainer<AxVsockDevice>) {
    use self::device::register_vsock_device;
    info!("Initialize vsock subsystem...");
    if let Some(dev) = vsock_devs.take_one() {
        info!("  use vsock 0: {:?}", dev.device_name());
        if let Err(e) = register_vsock_device(dev) {
            warn!("Failed to initialize vsock device: {:?}", e);
        }
    } else {
        warn!("  No vsock device found!");
    }
}

/// Poll all network interfaces for new events.
/// Backpressure for loopback UDP receive queues.
static UDP_RX_PRESSURE: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
static UDP_PRESSURE_WAITERS: axpoll::PollSet = axpoll::PollSet::new();

pub(crate) fn udp_rx_pressure() -> bool {
    UDP_RX_PRESSURE.load(core::sync::atomic::Ordering::Acquire)
}

pub(crate) fn set_udp_rx_pressure() {
    UDP_RX_PRESSURE.store(true, core::sync::atomic::Ordering::Release);
}

pub(crate) fn register_udp_pressure_waker(waker: &core::task::Waker) {
    UDP_PRESSURE_WAITERS.register(waker);
}

pub(crate) fn unregister_udp_pressure_waker(waker: &core::task::Waker) {
    UDP_PRESSURE_WAITERS.unregister(waker);
}

pub(crate) fn udp_socket_pressured(socket: &smoltcp::socket::udp::Socket<'_>) -> bool {
    let capacity = socket.payload_recv_capacity();
    capacity != 0 && socket.recv_queue().saturating_mul(4) >= capacity.saturating_mul(3)
}

/// Hysteresis low watermark used before waking senders blocked by receive
/// pressure. Draining only below the high watermark would wake a blocked
/// sender after a single receive and reduce every burst to one datagram.
pub(crate) fn udp_socket_pressure_released(socket: &smoltcp::socket::udp::Socket<'_>) -> bool {
    let capacity = socket.payload_recv_capacity();
    capacity == 0 || socket.recv_queue().saturating_mul(4) <= capacity
}

pub(crate) enum LoopbackDelivery {
    Delivered,
    Fallback,
}

/// Deliver an IPv4 loopback UDP datagram directly into every matching receive
/// queue, skipping the loopback device and full packet processing. If no UDP
/// socket accepts the destination, return `Fallback` so the normal stack can
/// handle it (including ICMP port-unreachable responses).
pub(crate) fn deliver_loopback_udp4(
    sender: smoltcp::iface::SocketHandle,
    source_addr: IpAddress,
    dst: smoltcp::wire::IpEndpoint,
    payload: &[u8],
) -> AxResult<LoopbackDelivery> {
    if !dst.addr.is_loopback() {
        return Ok(LoopbackDelivery::Fallback);
    }
    if let IpAddress::Ipv4(addr) = dst.addr
        && addr.is_broadcast()
    {
        return Ok(LoopbackDelivery::Fallback);
    }
    let mut sockets = SOCKET_SET.inner.lock();
    let sender_port = {
        let sender_socket = sockets.get::<smoltcp::socket::udp::Socket>(sender);
        if !sender_socket.is_open() {
            return Err(AxError::NotConnected);
        }
        sender_socket.endpoint().port
    };
    let source_endpoint = smoltcp::wire::IpEndpoint {
        addr: source_addr,
        port: sender_port,
    };

    // Waking receive tasks may enqueue them in the scheduler. Keep the socket
    // set locked only while preemption is disabled, matching poll_interfaces.
    // Do not immediately preempt the sender for each datagram: the receiver is
    // queued and runs when the sender blocks or exhausts its time slice, which
    // lets burst senders fill a batch before switching tasks.
    let guard = axtask::no_preempt();
    let (matched, any_pressured) = {
        let _defer = axtask::future::defer_wake_preemption();
        let mut matched = false;
        let mut any_pressured = false;
        for (handle, socket) in sockets.iter_mut() {
            let smoltcp::socket::Socket::Udp(udp) = socket else {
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
            matched = true;
            let mut queued_bytes = false;
            if loopback_udp::zc_active()
                && let Some(queue) = loopback_udp::lookup_queue(handle)
                && queue.has_packets()
            {
                queue.push_bytes(source_endpoint, payload.to_vec());
                queued_bytes = true;
            }
            if !queued_bytes {
                udp.enqueue_loopback(source_endpoint, dst.addr, payload);
            }
            any_pressured |= udp_socket_pressured(udp);
        }
        (matched, any_pressured)
    };
    drop(sockets);
    drop(guard);
    if any_pressured {
        set_udp_rx_pressure();
    }
    Ok(if matched {
        LoopbackDelivery::Delivered
    } else {
        LoopbackDelivery::Fallback
    })
}

/// Whether all destination loopback sockets matching this endpoint are near
/// their receive limit. If another matching socket still has capacity, do not
/// block the sender because at least that socket can receive the datagram.
pub(crate) fn loopback_udp_destination_congested(dst: smoltcp::wire::IpEndpoint) -> bool {
    if !dst.addr.is_loopback() {
        return false;
    }
    let sockets = SOCKET_SET.inner.lock();
    let mut matched = false;
    let mut all_pressured = true;
    for (handle, socket) in sockets.iter() {
        let smoltcp::socket::Socket::Udp(udp) = socket else {
            continue;
        };
        let endpoint = udp.endpoint();
        let address_matches = match endpoint.addr {
            None => true,
            Some(addr) => addr.is_unspecified() || addr == dst.addr,
        };
        if address_matches && endpoint.port == dst.port {
            matched = true;
            let zc_pressured = loopback_udp::zc_active()
                && loopback_udp::lookup_queue(handle)
                    .is_some_and(|queue| queue.is_pressured());
            if !udp_socket_pressured(udp) && !zc_pressured {
                all_pressured = false;
                break;
            }
        }
    }
    matched && all_pressured
}

/// Re-evaluate UDP receive backpressure after a destination queue changed.
/// The high watermark (75%) is used symmetrically: as soon as a receiving
/// socket drops below 75%, `wake_waiters` wakes blocked senders so one
/// unrelated socket at 50–75% can never pin them. The flag clear and scan are
/// serialized under the socket-set lock with `Service::poll`'s set path.
pub(crate) fn recompute_udp_rx_pressure(wake_waiters: bool) {
    if !UDP_RX_PRESSURE.load(core::sync::atomic::Ordering::Acquire) {
        return;
    }
    let (cleared, any_pressured) = {
        let sockets = SOCKET_SET.inner.lock();
        let any_zc = loopback_udp::any_pressured();
        let any_pressured = any_zc
            || sockets.iter().any(|(_, socket)| match socket {
                smoltcp::socket::Socket::Udp(udp) => udp_socket_pressured(udp),
                _ => false,
            });
        let cleared = if any_pressured {
            false
        } else {
            UDP_RX_PRESSURE.swap(false, core::sync::atomic::Ordering::AcqRel)
        };
        (cleared, any_pressured)
    };
    if wake_waiters || cleared || !any_pressured {
        UDP_PRESSURE_WAITERS.wake();
    }
}

fn poll_interfaces_impl(preemptible: bool) {
    loop {
        let more = {
            let mut service = get_service();
            let mut sockets = SOCKET_SET.inner.lock();
            if preemptible {
                // Local transports allow preemption at inner SpinNoIrq
                // boundaries; the outer locks are sleeping axsync mutexes.
                service.poll(&mut sockets)
            } else {
                // Outer service/socket-set task mutexes are acquired above,
                // outside no_preempt. Every lock used inside Service::poll
                // (listener entries, pending ports, socket pool, poll sets, IRQ
                // wakers and allocator) is SpinNoIrq/non-blocking, so disabling
                // preemption here cannot hit an axsync slow path or block_on.
                let guard = axtask::no_preempt();
                let more = service.poll(&mut sockets);
                drop(sockets);
                drop(service);
                drop(guard);
                more
            }
        };
        if !more {
            break;
        }
        axtask::yield_now();
    }
}

pub fn poll_interfaces() {
    poll_interfaces_impl(false);
}

/// Like [`poll_interfaces`], but leaves preemption enabled so timer wakeups
/// are not delayed by the whole stack poll. Used by transports that only
/// wait on local socket state (Unix-domain sockets).
pub fn poll_interfaces_preemptible() {
    poll_interfaces_impl(true);
}
