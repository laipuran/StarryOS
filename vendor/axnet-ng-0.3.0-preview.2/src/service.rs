// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::{sync::Arc, vec::Vec};
use core::task::Waker;

use axerrno::{AxError, AxResult, LinuxError};
use axhal::time::{NANOS_PER_MICROS, TimeValue, wall_time_nanos};
use axpoll::PollSet;
use axtask::future::{TimerWaker, mark_deferred_wake, register_timer_waker};
use smoltcp::{
    iface::{Interface, MulticastError, SocketHandle, SocketSet},
    time::Instant,
    wire::{HardwareAddress, IpAddress, IpListenEndpoint, Ipv4Address},
};

use crate::{LISTEN_TABLE, SOCKET_SET, options::Ipv4MulticastGroup, router::Router};

fn now() -> Instant {
    Instant::from_micros_const((wall_time_nanos() / NANOS_PER_MICROS) as i64)
}

fn multicast_error(error: MulticastError) -> AxError {
    match error {
        MulticastError::GroupTableFull => AxError::from(LinuxError::ENOBUFS),
        MulticastError::Unaddressable => AxError::InvalidInput,
    }
}

fn udp_multicast_group(
    socket: SocketHandle,
    group: Ipv4Address,
    device_index: usize,
) -> AxResult<()> {
    SOCKET_SET.with_socket_mut::<smoltcp::socket::udp::Socket<'static>, _, _>(socket, |socket| {
        socket
            .join_multicast_group(IpAddress::Ipv4(group), device_index as u32)
            .map_err(multicast_error)
    })
}

fn udp_multicast_leave(socket: SocketHandle, group: Ipv4Address, device_index: usize) -> bool {
    SOCKET_SET.with_socket_mut::<smoltcp::socket::udp::Socket<'static>, _, _>(socket, |socket| {
        socket.leave_multicast_group(IpAddress::Ipv4(group), device_index as u32)
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MulticastSocketKind {
    Tcp,
    Udp,
}

#[derive(Clone, Copy)]
struct SocketMembership {
    socket: SocketHandle,
    group: Ipv4Address,
    device_index: usize,
}

const MAX_LOCAL_ROUNDS: usize = 64;

pub struct Service {
    pub iface: Interface,
    router: Router,
    timeout: Option<TimerWaker>,
    timeout_at: Option<Instant>,
    timer_waiters: Arc<PollSet>,
    multicast_memberships: Vec<SocketMembership>,
}
impl Service {
    pub fn new(mut router: Router) -> Self {
        let config = smoltcp::iface::Config::new(HardwareAddress::Ip);
        let iface = Interface::new(config, &mut router, now());

        Self {
            iface,
            router,
            multicast_memberships: Vec::new(),
            timeout: None,
            timeout_at: None,
            timer_waiters: Arc::new(PollSet::new()),
        }
    }

    /// Poll the interface for at most `MAX_LOCAL_ROUNDS` local delivery rounds.
    /// Returns true when pending work remains so the caller can yield, release
    /// the stack locks, and continue in bounded batches.
    pub fn poll(&mut self, sockets: &mut SocketSet) -> bool {
        let timestamp = now();
        let mut rounds = 0usize;
        self.router.poll(timestamp);
        loop {
            self.iface.poll(timestamp, &mut self.router, sockets);
            if self.iface.take_loopback_udp_blocked() {
                crate::set_udp_rx_pressure();
            }
            LISTEN_TABLE.wake_accept_ready(sockets);
            if !self.router.dispatch(timestamp) {
                return self.router.has_pending();
            }
            rounds += 1;
            if rounds >= MAX_LOCAL_ROUNDS {
                return true;
            }
            // Do not starve external ingress during long local bursts.
            if rounds % 32 == 0 {
                self.router.poll(timestamp);
            }
        }
    }

    // Loopback has no Ethernet MTU. Enqueue the complete packet on the local
    // ingress queue; the caller polls interfaces after releasing the service
    // lock so no spin/blocking lock is held across a poll or wake.
    pub fn send_loopback_v6(&mut self, packet: alloc::vec::Vec<u8>) -> axerrno::AxResult {
        let dst = IpAddress::Ipv6(core::net::Ipv6Addr::LOCALHOST);
        let rule = self
            .router
            .table
            .lookup(&dst)
            .ok_or(axerrno::LinuxError::ENETUNREACH)?;
        let frame = crate::device::Frame::new(packet);
        if !self.router.deliver_local(frame, rule.dev) {
            return Err(axerrno::AxError::WouldBlock);
        }
        Ok(())
    }

    pub fn route_uses_gateway(&self, dst_addr: &IpAddress) -> bool {
        self.router
            .table
            .lookup(dst_addr)
            .is_some_and(|rule| rule.via.is_some())
    }

    pub fn get_source_address(&self, dst_addr: &IpAddress) -> Option<IpAddress> {
        self.router.table.lookup(dst_addr).map(|rule| rule.src)
    }

    pub fn device_mask_for(&self, endpoint: &IpListenEndpoint) -> u32 {
        match endpoint.addr {
            Some(addr) => self
                .router
                .table
                .lookup(&addr)
                .map_or(0, |it| 1u32 << it.dev),
            None => u32::MAX,
        }
    }

    fn multicast_device(&self, request: Ipv4MulticastGroup) -> AxResult<usize> {
        if !request.group.is_multicast() {
            return Err(AxError::InvalidInput);
        }

        let group = Ipv4Address::from(request.group.octets());
        let device_index = if request.interface_index == 0 {
            self.router
                .table
                .lookup(&IpAddress::Ipv4(group))
                .map(|rule| rule.dev)
        } else {
            // The router installs loopback first, then eth0, matching Linux ifindex 1 and 2.
            request
                .interface_index
                .checked_sub(1)
                .and_then(|index| usize::try_from(index).ok())
                .filter(|index| *index < self.router.devices.len())
        }
        .ok_or_else(|| AxError::from(LinuxError::ENODEV))?;

        Ok(device_index)
    }

    pub(crate) fn join_multicast_group(
        &mut self,
        socket: SocketHandle,
        request: Ipv4MulticastGroup,
        kind: MulticastSocketKind,
    ) -> AxResult<()> {
        let device_index = self.multicast_device(request)?;
        let group = request.group;
        let mut first_on_device = true;
        for member in &self.multicast_memberships {
            if member.group == group && member.device_index == device_index {
                if member.socket == socket {
                    return Err(LinuxError::EADDRINUSE.into());
                }
                first_on_device = false;
            }
        }
        self.multicast_memberships
            .try_reserve(1)
            .map_err(|_| AxError::from(LinuxError::ENOBUFS))?;

        if kind == MulticastSocketKind::Udp {
            udp_multicast_group(socket, group, device_index)?;
        }

        if first_on_device {
            if let Err(error) = self
                .iface
                .join_multicast_group_on_device(IpAddress::Ipv4(group), device_index as u32)
            {
                if kind == MulticastSocketKind::Udp {
                    udp_multicast_leave(socket, group, device_index);
                }
                return Err(multicast_error(error));
            }
        }

        self.multicast_memberships.push(SocketMembership {
            socket,
            group,
            device_index,
        });
        Ok(())
    }

    pub(crate) fn leave_multicast_group(
        &mut self,
        socket: SocketHandle,
        request: Ipv4MulticastGroup,
        kind: MulticastSocketKind,
    ) -> AxResult<()> {
        let device_index = self.multicast_device(request)?;
        let group = request.group;

        let Some(index) = self.multicast_memberships.iter().position(|member| {
            member.socket == socket && member.group == group && member.device_index == device_index
        }) else {
            return Err(AxError::from(LinuxError::EADDRNOTAVAIL));
        };

        if kind == MulticastSocketKind::Udp && !udp_multicast_leave(socket, group, device_index) {
            return Err(AxError::from(LinuxError::EADDRNOTAVAIL));
        }

        self.remove_multicast_membership(index);
        Ok(())
    }

    pub(crate) fn release_multicast_memberships(&mut self, socket: SocketHandle) {
        let mut index = 0;
        while index < self.multicast_memberships.len() {
            if self.multicast_memberships[index].socket == socket {
                self.remove_multicast_membership(index);
            } else {
                index += 1;
            }
        }
    }

    fn remove_multicast_membership(&mut self, index: usize) {
        let member = self.multicast_memberships.swap_remove(index);
        if !self
            .multicast_memberships
            .iter()
            .any(|other| other.group == member.group && other.device_index == member.device_index)
        {
            self.iface
                .leave_multicast_group_on_device(
                    IpAddress::Ipv4(member.group),
                    member.device_index as u32,
                )
                .unwrap();
        }
    }

    pub fn register_waker(&mut self, mask: u32, waker: &Waker) {
        self.register_waker_inner(mask, false, waker);
    }

    /// Register only stack timers and non-loopback device wakeups. Sockets
    /// whose data plane uses their own smoltcp waker must not join the shared
    /// loopback poll set.
    pub fn register_io_waker(&mut self, mask: u32, waker: &Waker) {
        self.register_waker_inner(mask, true, waker);
    }

    pub fn register_device_waker(&mut self, mask: u32, waker: &Waker) {
        for (i, device) in self.router.devices.iter().enumerate() {
            if mask & (1 << i) != 0 && !device.is_loopback() {
                device.register_waker(waker);
            }
        }
    }

    pub fn unregister_waker(&mut self, mask: u32, waker: &Waker) {
        self.unregister_waker_inner(mask, false, waker);
    }

    pub fn unregister_io_waker(&mut self, mask: u32, waker: &Waker) {
        self.unregister_waker_inner(mask, true, waker);
    }

    pub fn unregister_device_waker(&mut self, mask: u32, waker: &Waker) {
        for (i, device) in self.router.devices.iter().enumerate() {
            if mask & (1 << i) != 0 && !device.is_loopback() {
                device.unregister_waker(waker);
            }
        }
    }

    fn unregister_waker_inner(&mut self, mask: u32, skip_loopback: bool, waker: &Waker) {
        self.timer_waiters.unregister(waker);
        for (i, device) in self.router.devices.iter().enumerate() {
            if mask & (1 << i) != 0 && !(skip_loopback && device.is_loopback()) {
                device.unregister_waker(waker);
            }
        }
    }

    fn register_waker_inner(&mut self, mask: u32, skip_loopback: bool, waker: &Waker) {
        let now_instant = now();
        let next = self.iface.poll_at(now_instant, &SOCKET_SET.inner.lock());

        match next {
            Some(t) if t <= now_instant => {
                // The stack needs an immediate poll rather than an armed timer.
                // Mark deferred state so the registration caller advances the
                // stack after releasing the service/socket locks; waking only
                // this waker here causes block_on to spin on the same expired
                // deadline without ever running the interface poll.
                self.timeout = None;
                self.timeout_at = None;
                mark_deferred_wake();
            }
            Some(t) => {
                if self.timeout_at != Some(t) || self.timeout.is_none() {
                    self.timeout = None;
                    let next = TimeValue::from_micros(t.total_micros() as _);
                    let timer_waker = Waker::from(self.timer_waiters.clone());
                    let timer = register_timer_waker(next, &timer_waker);
                    if timer.is_expired() {
                        self.timeout = None;
                        self.timeout_at = None;
                        mark_deferred_wake();
                    } else {
                        self.timeout = Some(timer);
                        self.timeout_at = Some(t);
                        self.timer_waiters.register(waker);
                    }
                } else {
                    self.timer_waiters.register(waker);
                }
            }
            None => {
                self.timeout = None;
                self.timeout_at = None;
            }
        }

        for (i, device) in self.router.devices.iter().enumerate() {
            if mask & (1 << i) != 0 && !(skip_loopback && device.is_loopback()) {
                device.register_waker(waker);
            }
        }
    }
}
