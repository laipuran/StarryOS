use alloc::{boxed::Box, vec::Vec};
use core::{
    pin::Pin,
    task::{Context, Waker},
};

use axerrno::{AxError, AxResult, LinuxError};
use axhal::time::{NANOS_PER_MICROS, TimeValue, wall_time_nanos};
use axtask::future::sleep_until;
use smoltcp::{
    iface::{Interface, MulticastError, SocketHandle, SocketSet},
    time::Instant,
    wire::{HardwareAddress, IpAddress, IpListenEndpoint, Ipv4Address},
};

use crate::{SOCKET_SET, options::Ipv4MulticastGroup, router::Router};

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

pub struct Service {
    pub iface: Interface,
    router: Router,
    timeout: Option<Pin<Box<dyn Future<Output = ()> + Send>>>,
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
        }
    }

    pub fn poll(&mut self, sockets: &mut SocketSet) -> bool {
        let timestamp = now();

        self.router.poll(timestamp);
        self.iface.poll(timestamp, &mut self.router, sockets);
        self.router.dispatch(timestamp)
    }

    // Loopback has no Ethernet MTU. Submit the complete packet to the local
    // device and let normal ingress demultiplex it before the sender can close.
    pub fn send_loopback_v6(&mut self, packet: &[u8]) -> axerrno::AxResult {
        let dst = IpAddress::Ipv6(core::net::Ipv6Addr::LOCALHOST);
        let rule = self
            .router
            .table
            .lookup(&dst)
            .ok_or(axerrno::LinuxError::ENETUNREACH)?;
        if !self.router.devices[rule.dev].send(dst, packet, now()) {
            return Err(axerrno::AxError::WouldBlock);
        }
        let mut sockets = SOCKET_SET.inner.lock();
        while self.poll(&mut sockets) {}
        Ok(())
    }

    pub fn get_source_address(&self, dst_addr: &IpAddress) -> IpAddress {
        let Some(rule) = self.router.table.lookup(dst_addr) else {
            panic!("no route to destination: {dst_addr}");
        };
        rule.src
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
        let next = self.iface.poll_at(now(), &SOCKET_SET.inner.lock());

        if let Some(t) = next {
            let next = TimeValue::from_micros(t.total_micros() as _);

            // drop old timeout future
            self.timeout = None;

            let mut fut = Box::pin(sleep_until(next));
            let mut cx = Context::from_waker(waker);

            if fut.as_mut().poll(&mut cx).is_ready() {
                waker.wake_by_ref();
                return;
            } else {
                self.timeout = Some(fut);
            }
        }

        for (i, device) in self.router.devices.iter().enumerate() {
            if mask & (1 << i) != 0 {
                device.register_waker(waker);
            }
        }
    }
}
