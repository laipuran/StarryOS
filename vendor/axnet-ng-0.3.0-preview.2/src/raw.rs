use alloc::{boxed::Box, vec, vec::Vec};
use core::{
    net::{Ipv6Addr, SocketAddr, SocketAddrV6},
    sync::atomic::{AtomicU32, Ordering},
    task::{Context, Waker},
};

use axerrno::{AxError, AxResult, LinuxError};
use axio::prelude::*;
use axpoll::{IoEvents, PollSet, Pollable};
use smoltcp::{
    iface::SocketHandle,
    socket::raw,
    wire::{IPV6_HEADER_LEN, IpProtocol, IpVersion, Ipv6Packet, Ipv6Repr},
};
use spin::RwLock;

use crate::{
    CMsgData, RecvFlags, RecvOptions, SOCKET_SET, SendFlags, SendOptions, Shutdown, SocketAddrEx, SocketOps,
    general::GeneralOptions,
    get_service,
    options::{Configurable, GetSocketOption, SetSocketOption},
    poll_interfaces,
};

/// Independently selectable RFC 3542 and RFC 2292 control messages.
#[derive(Clone, Copy)]
pub enum RecvControl {
    PacketInfo,
    HopLimit,
    TrafficClass,
    Routing,
    HopOptions,
    DestOptions,
    OldPacketInfo,
    OldHopLimit,
    OldRouting,
    OldHopOptions,
    OldDestOptions,
}

/// Per-packet IPv6 control data, independent of the syscall ABI.
pub enum Control {
    HopLimit(i32),
    TrafficClass(i32),
    Received(RecvControl, Vec<u8>),
}

struct State {
    bound: Ipv6Addr,
    connected: bool,
    read_closed: bool,
    write_closed: bool,
}

/// IPv6 raw endpoint. The only configured IPv6 route is ::1/128.
pub struct RawV6Socket {
    handle: SocketHandle,
    protocol: IpProtocol,
    general: GeneralOptions,
    controls: AtomicU32,
    state: RwLock<State>,
    close_event: PollSet,
}

impl RawV6Socket {
    pub fn new(protocol: u8) -> Self {
        let protocol = IpProtocol::from(protocol);
        // Transmission goes directly to the local device, not the Ethernet TX ring.
        let mut socket = raw::Socket::new(
            Some(IpVersion::Ipv6),
            Some(protocol),
            raw::PacketBuffer::new(vec![raw::PacketMetadata::EMPTY; 64], vec![0; 65536]),
            raw::PacketBuffer::new(vec![], vec![]),
        );
        if protocol == IpProtocol::Icmpv6 {
            socket.set_checksum_offset(Some(2));
        }
        let general = GeneralOptions::new();
        general.set_device_mask(u32::MAX);
        Self {
            handle: SOCKET_SET.add(socket),
            protocol,
            general,
            controls: AtomicU32::new(0),
            state: RwLock::new(State {
                bound: Ipv6Addr::UNSPECIFIED,
                connected: false,
                read_closed: false,
                write_closed: false,
            }),
            close_event: PollSet::new(),
        }
    }

    fn with_socket<T>(&self, f: impl FnOnce(&mut raw::Socket) -> T) -> T {
        SOCKET_SET.with_socket_mut::<raw::Socket, _, _>(self.handle, f)
    }

    pub fn recv_control(&self, kind: RecvControl) -> bool {
        self.controls.load(Ordering::Relaxed) & (1 << kind as u32) != 0
    }

    pub fn set_recv_control(&self, kind: RecvControl, enabled: bool) {
        let bit = 1 << kind as u32;
        if enabled {
            self.controls.fetch_or(bit, Ordering::Relaxed);
        } else {
            self.controls.fetch_and(!bit, Ordering::Relaxed);
        }
    }

    fn ancillary(&self, packet: &Ipv6Packet<&[u8]>, offset: usize, out: &mut Vec<CMsgData>) {
        use RecvControl::*;
        let mask = self.controls.load(Ordering::Relaxed);
        if mask == 0 {
            return;
        }
        let mut emit = |kind: RecvControl, bytes: &[u8]| {
            if mask & (1 << kind as u32) != 0 {
                out.push(Box::new(Control::Received(kind, bytes.to_vec())));
            }
        };
        let mut info = [0; 20];
        info[..16].copy_from_slice(&packet.dst_addr().octets());
        // lo is the first interface, with one-based Linux interface index.
        info[16..].copy_from_slice(&1u32.to_ne_bytes());
        emit(PacketInfo, &info);
        emit(OldPacketInfo, &info);
        let hops = i32::from(packet.hop_limit()).to_ne_bytes();
        emit(HopLimit, &hops);
        emit(OldHopLimit, &hops);
        emit(
            TrafficClass,
            &i32::from(packet.traffic_class()).to_ne_bytes(),
        );
        let mut next = packet.next_header();
        let mut headers = &packet.as_ref()[IPV6_HEADER_LEN..offset];
        while !headers.is_empty() {
            // The full chain was validated by ipv6_payload before enqueue.
            let (header, rest) = headers.split_at((headers[1] as usize + 1) * 8);
            let (modern, old) = match next {
                IpProtocol::HopByHop => (HopOptions, OldHopOptions),
                IpProtocol::Ipv6Route => (Routing, OldRouting),
                IpProtocol::Ipv6Opts => (DestOptions, OldDestOptions),
                _ => break,
            };
            emit(modern, header);
            emit(old, header);
            next = header[0].into();
            headers = rest;
        }
    }

    fn destination(&self, addr: SocketAddrEx) -> AxResult<()> {
        let SocketAddr::V6(v6) = addr.into_ip()? else {
            return Err(LinuxError::EAFNOSUPPORT.into());
        };
        if v6.port() != 0 && v6.port() != u8::from(self.protocol) as u16 {
            return Err(AxError::InvalidInput);
        }
        if !v6.ip().is_loopback() && !v6.ip().is_unspecified() {
            return Err(LinuxError::ENETUNREACH.into());
        }
        Ok(())
    }
}

impl Configurable for RawV6Socket {
    fn get_option_inner(&self, opt: &mut GetSocketOption) -> AxResult<bool> {
        match opt {
            GetSocketOption::Ipv6Checksum(val) => {
                **val = self.with_socket(|s| s.checksum_offset().map_or(-1, |n| n as i32));
            }
            GetSocketOption::Icmp6Filter(val) if self.protocol == IpProtocol::Icmpv6 => {
                **val = self.with_socket(|s| *s.icmp_filter());
            }
            _ => return self.general.get_option_inner(opt),
        }
        Ok(true)
    }

    fn set_option_inner(&self, opt: SetSocketOption) -> AxResult<bool> {
        match opt {
            SetSocketOption::Ipv6Checksum(&offset) => {
                if self.protocol == IpProtocol::Icmpv6 || (offset >= 0 && offset % 2 != 0) {
                    return Err(AxError::InvalidInput);
                }
                self.with_socket(|s| s.set_checksum_offset(usize::try_from(offset).ok()));
            }
            SetSocketOption::Icmp6Filter(mask) if self.protocol == IpProtocol::Icmpv6 => {
                self.with_socket(|s| *s.icmp_filter() = *mask);
            }
            _ => return self.general.set_option_inner(opt),
        }
        Ok(true)
    }
}

impl SocketOps for RawV6Socket {
    fn bind(&self, addr: SocketAddrEx) -> AxResult {
        let SocketAddr::V6(v6) = addr.into_ip()? else {
            return Err(LinuxError::EAFNOSUPPORT.into());
        };
        if !v6.ip().is_unspecified() && !v6.ip().is_loopback() {
            return Err(LinuxError::EADDRNOTAVAIL.into());
        }
        self.state.write().bound = *v6.ip();
        Ok(())
    }

    fn connect(&self, addr: SocketAddrEx) -> AxResult {
        self.destination(addr)?;
        let mut state = self.state.write();
        state.bound = Ipv6Addr::LOCALHOST;
        state.connected = true;
        Ok(())
    }

    fn local_addr(&self) -> AxResult<SocketAddrEx> {
        let port = u8::from(self.protocol) as u16;
        Ok(SocketAddrEx::Ip((self.state.read().bound, port).into()))
    }

    fn peer_addr(&self) -> AxResult<SocketAddrEx> {
        if !self.state.read().connected {
            return Err(AxError::NotConnected);
        }
        Ok(SocketAddrEx::Ip((Ipv6Addr::LOCALHOST, 0).into()))
    }

    fn send(&self, mut src: impl Read + IoBuf, options: SendOptions) -> AxResult<usize> {
        if self.state.read().write_closed {
            return Err(LinuxError::EPIPE.into());
        }
        if let Some(addr) = options.to {
            self.destination(addr)?;
        } else if !self.state.read().connected {
            return Err(LinuxError::EDESTADDRREQ.into());
        }
        let len = src.remaining();
        if len > 65536 - IPV6_HEADER_LEN {
            return Err(LinuxError::EMSGSIZE.into());
        }
        let offset = self.with_socket(|s| s.checksum_offset());
        if offset.is_some_and(|n| n + 2 > len) {
            return Err(AxError::InvalidInput);
        }
        let mut hops = 64;
        let mut class = 0;
        for msg in options.cmsg {
            match msg.downcast_ref::<Control>() {
                Some(Control::HopLimit(v)) if (-1..=255).contains(v) => {
                    hops = u8::try_from(*v).unwrap_or(64)
                }
                Some(Control::TrafficClass(v)) if (-1..=255).contains(v) => {
                    class = u8::try_from(*v).unwrap_or(0)
                }
                _ => return Err(AxError::InvalidInput),
            }
        }
        let mut bytes = vec![0; IPV6_HEADER_LEN + len];
        let mut packet = Ipv6Packet::new_unchecked(&mut bytes[..]);
        Ipv6Repr {
            src_addr: Ipv6Addr::LOCALHOST,
            dst_addr: Ipv6Addr::LOCALHOST,
            next_header: self.protocol,
            payload_len: len,
            hop_limit: hops,
        }
        .emit(&mut packet);
        packet.set_traffic_class(class);
        src.read_exact(packet.payload_mut())?;
        if let Some(n) = offset {
            packet.payload_mut()[n..n + 2].fill(0);
            let view = Ipv6Packet::new_unchecked(&bytes[..]);
            let sum = raw::ipv6_checksum(&view, self.protocol, view.payload());
            bytes[IPV6_HEADER_LEN + n..IPV6_HEADER_LEN + n + 2].copy_from_slice(&sum.to_be_bytes());
        }
        let force_nonblock = options.flags.contains(SendFlags::DONTWAIT);
        self.general.send_poller_with(self, force_nonblock, || {
            poll_interfaces();
            get_service().send_loopback_v6(bytes.clone())?;
            poll_interfaces();
            Ok(())
        })?;
        Ok(len)
    }

    fn recv(&self, mut dst: impl Write, mut options: RecvOptions) -> AxResult<usize> {
        let force_nonblock = options.flags.contains(RecvFlags::DONTWAIT);
        self.general.recv_poller_with(self, force_nonblock, || {
            poll_interfaces();
            if self.state.read().read_closed {
                return Ok(0);
            }
            self.with_socket(|s| {
                let bytes = if options.flags.contains(RecvFlags::PEEK) {
                    s.peek()
                } else {
                    s.recv()
                }
                .map_err(|_| AxError::WouldBlock)?;
                let packet = Ipv6Packet::new_unchecked(bytes);
                let (_, offset) = raw::ipv6_payload(&packet).ok_or(AxError::InvalidInput)?;
                let payload = &bytes[offset..];
                let n = dst.write(payload)?;
                if let Some(addr) = options.from.as_deref_mut() {
                    *addr = SocketAddrEx::Ip(SocketAddrV6::new(packet.src_addr(), 0, 0, 0).into());
                }
                if let Some(set) = options.from_set.as_deref_mut() {
                    *set = true;
                }
                if let Some(out) = options.cmsg.as_deref_mut() {
                    self.ancillary(&packet, offset, out);
                }
                Ok(if options.flags.contains(RecvFlags::TRUNCATE) {
                    payload.len()
                } else {
                    n
                })
            })
        })
    }

    fn shutdown(&self, how: Shutdown) -> AxResult {
        let mut state = self.state.write();
        if !state.connected {
            return Err(AxError::NotConnected);
        }
        state.read_closed |= how.has_read();
        state.write_closed |= how.has_write();
        drop(state);
        self.close_event.wake();
        Ok(())
    }
}

impl Pollable for RawV6Socket {
    fn poll(&self) -> IoEvents {
        poll_interfaces();
        let mut events = IoEvents::OUT;
        events.set(
            IoEvents::IN,
            self.state.read().read_closed || self.with_socket(|s| s.can_recv()),
        );
        events
    }

    fn register(&self, cx: &mut Context<'_>, events: IoEvents) {
        if events.contains(IoEvents::IN) {
            self.close_event.register(cx.waker());
            self.general.register_waker(cx.waker());
        }
    }

    fn unregister(&self, waker: &Waker, events: IoEvents) {
        if events.contains(IoEvents::IN) {
            self.close_event.unregister(waker);
            self.general.unregister_waker(waker);
        }
    }
}

impl Drop for RawV6Socket {
    fn drop(&mut self) {
        SOCKET_SET.remove(self.handle);
    }
}
