// Modified by Team 又是内核 (2026) from starry-smoltcp 0.12.1-preview.1 (crates.io).
use super::*;
#[cfg(feature = "socket-dns")]
use crate::socket::dns::Socket as DnsSocket;
#[cfg(feature = "socket-udp")]
use crate::socket::udp::Socket as UdpSocket;

impl InterfaceInner {
    #[allow(dead_code)]
    pub(super) fn process_udp<'frame>(
        &mut self,
        sockets: &mut SocketSet,
        meta: PacketMeta,
        handled_by_raw_socket: bool,
        ip_repr: IpRepr,
        ip_payload: &'frame [u8],
    ) -> Option<Packet<'frame>> {
        let checksum = self.caps.checksum;
        self.process_udp_with_caps(
            sockets,
            meta,
            handled_by_raw_socket,
            ip_repr,
            ip_payload,
            checksum,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn process_udp_with_caps<'frame>(
        &mut self,
        sockets: &mut SocketSet,
        meta: PacketMeta,
        handled_by_raw_socket: bool,
        ip_repr: IpRepr,
        ip_payload: &'frame [u8],
        checksum: ChecksumCapabilities,
    ) -> Option<Packet<'frame>> {
        let (src_addr, dst_addr) = (ip_repr.src_addr(), ip_repr.dst_addr());
        let udp_packet = check!(UdpPacket::new_checked(ip_payload));
        let udp_repr = check!(UdpRepr::parse(
            &udp_packet,
            &src_addr,
            &dst_addr,
            &checksum
        ));

        #[cfg(feature = "socket-udp")]
        {
            #[cfg(all(feature = "multicast", feature = "packetmeta-id"))]
            let multicast_joined =
                dst_addr.is_multicast() && self.has_multicast_group_on_device(dst_addr, meta.id);

            let mut received_any = false;
            for udp_socket in sockets
                .items_mut()
                .filter_map(|i| UdpSocket::downcast_mut(&mut i.socket))
            {
                if udp_socket.accepts(self, &ip_repr, &udp_repr) {
                    #[cfg(all(feature = "multicast", feature = "packetmeta-id"))]
                    if !udp_socket.accepts_multicast(meta, &ip_repr, multicast_joined) {
                        continue;
                    }
                    received_any = true;
                    udp_socket.process(self, meta, &ip_repr, &udp_repr, udp_packet.payload());
                    if src_addr.is_loopback()
                        && dst_addr.is_loopback()
                        && udp_socket.payload_recv_capacity() != 0
                        && udp_socket.recv_queue() * 4
                            >= udp_socket.payload_recv_capacity() * 3
                    {
                        self.loopback_udp_blocked = true;
                    }
                }
            }
            if received_any {
                return None;
            }
        }

        #[cfg(feature = "socket-dns")]
        for dns_socket in sockets
            .items_mut()
            .filter_map(|i| DnsSocket::downcast_mut(&mut i.socket))
        {
            if dns_socket.accepts(&ip_repr, &udp_repr) {
                dns_socket.process(self, &ip_repr, &udp_repr, udp_packet.payload());
                return None;
            }
        }

        if dst_addr.is_multicast() {
            return None;
        }

        // The packet wasn't handled by a socket, send an ICMP port unreachable packet.
        match ip_repr {
            #[cfg(feature = "proto-ipv4")]
            IpRepr::Ipv4(_) if handled_by_raw_socket => None,
            #[cfg(feature = "proto-ipv6")]
            IpRepr::Ipv6(_) if handled_by_raw_socket => None,
            #[cfg(feature = "proto-ipv4")]
            IpRepr::Ipv4(ipv4_repr) => {
                let payload_len =
                    icmp_reply_payload_len(ip_payload.len(), IPV4_MIN_MTU, ipv4_repr.buffer_len());
                let icmpv4_reply_repr = Icmpv4Repr::DstUnreachable {
                    reason: Icmpv4DstUnreachable::PortUnreachable,
                    header: ipv4_repr,
                    data: &ip_payload[0..payload_len],
                };
                self.icmpv4_reply(ipv4_repr, icmpv4_reply_repr)
            }
            #[cfg(feature = "proto-ipv6")]
            IpRepr::Ipv6(ipv6_repr) => {
                let payload_len =
                    icmp_reply_payload_len(ip_payload.len(), IPV6_MIN_MTU, ipv6_repr.buffer_len());
                let icmpv6_reply_repr = Icmpv6Repr::DstUnreachable {
                    reason: Icmpv6DstUnreachable::PortUnreachable,
                    header: ipv6_repr,
                    data: &ip_payload[0..payload_len],
                };
                self.icmpv6_reply(ipv6_repr, icmpv6_reply_repr)
            }
        }
    }
}

#[cfg(all(
    test,
    feature = "socket-udp",
    feature = "multicast",
    feature = "packetmeta-id",
    feature = "proto-ipv4"
))]
mod test {
    use crate::{
        phy::{Medium, PacketMeta},
        socket::udp::{
            PacketBuffer as UdpPacketBuffer, PacketMetadata as UdpPacketMetadata,
            Socket as UdpSocket,
        },
        tests::setup,
        wire::{IpAddress, IpProtocol, IpRepr, Ipv4Address, Ipv4Cidr, Ipv4Repr, UdpPacket},
    };

    const LOCAL_PORT: u16 = 53;
    const REMOTE_PORT: u16 = 49_500;
    const PAYLOAD: &[u8] = b"joined";

    fn udp_buffer(packets: usize) -> UdpPacketBuffer<'static> {
        UdpPacketBuffer::new(
            std::vec![UdpPacketMetadata::EMPTY; packets],
            std::vec![0; 16 * packets],
        )
    }

    #[test]
    fn multicast_udp_delivery_requires_socket_membership_and_ingress_device() {
        let (mut iface, mut sockets, _) = setup(Medium::Ip);
        let group_address = Ipv4Address::new(239, 1, 2, 3);
        let group = IpAddress::Ipv4(group_address);

        let loopback_address = Ipv4Address::new(127, 0, 0, 1);
        let ethernet_address = Ipv4Address::new(10, 0, 2, 15);
        iface.update_ip_addrs(|ip_addrs| {
            ip_addrs.clear();
            ip_addrs
                .push(Ipv4Cidr::new(loopback_address, 8).into())
                .unwrap();
            ip_addrs
                .push(Ipv4Cidr::new(ethernet_address, 24).into())
                .unwrap();
        });
        assert_eq!(iface.inner.multicast_ipv4_addr(), Some(ethernet_address));

        iface.join_multicast_group_on_device(group, 1).unwrap();

        let mut socket = UdpSocket::new(udp_buffer(1), udp_buffer(0));
        socket.set_multicast_all(false);
        socket.bind(LOCAL_PORT).unwrap();
        let handle = sockets.add(socket);

        let src_addr = Ipv4Address::new(192, 168, 1, 2);
        let ip_repr = IpRepr::Ipv4(Ipv4Repr {
            src_addr,
            dst_addr: group_address,
            next_header: IpProtocol::Udp,
            payload_len: 8 + PAYLOAD.len(),
            hop_limit: 1,
        });
        let udp_len = (8 + PAYLOAD.len()) as u16;
        let mut udp_bytes = std::vec![0; udp_len as usize];
        {
            let mut packet = UdpPacket::new_unchecked(&mut udp_bytes[..]);
            packet.set_src_port(REMOTE_PORT);
            packet.set_dst_port(LOCAL_PORT);
            packet.set_len(udp_len);
            packet.set_checksum(0);
            packet.payload_mut().copy_from_slice(PAYLOAD);
        }

        let mut meta = PacketMeta::default();
        meta.id = 1;
        assert!(
            iface
                .context()
                .process_udp(&mut sockets, meta, false, ip_repr.clone(), &udp_bytes)
                .is_none()
        );
        assert!(!sockets.get_mut::<UdpSocket<'_>>(handle).can_recv());

        sockets
            .get_mut::<UdpSocket<'_>>(handle)
            .join_multicast_group(group, 1)
            .unwrap();
        meta.id = 0;
        assert!(
            iface
                .context()
                .process_udp(&mut sockets, meta, false, ip_repr.clone(), &udp_bytes)
                .is_none()
        );
        assert!(!sockets.get_mut::<UdpSocket<'_>>(handle).can_recv());

        meta.id = 1;
        assert!(
            iface
                .context()
                .process_udp(&mut sockets, meta, false, ip_repr.clone(), &udp_bytes)
                .is_none()
        );
        let (received, metadata) = sockets.get_mut::<UdpSocket<'_>>(handle).recv().unwrap();
        assert_eq!(received, PAYLOAD);
        assert_eq!(metadata.local_address, Some(group));

        assert!(
            sockets
                .get_mut::<UdpSocket<'_>>(handle)
                .leave_multicast_group(group, 1)
        );
        assert!(
            iface
                .context()
                .process_udp(&mut sockets, meta, false, ip_repr, &udp_bytes)
                .is_none()
        );
        assert!(!sockets.get_mut::<UdpSocket<'_>>(handle).can_recv());
    }
    #[test]
    fn multicast_all_default_delivers_to_other_matching_udp_sockets() {
        let (mut iface, mut sockets, _) = setup(Medium::Ip);
        let group_address = Ipv4Address::new(239, 1, 2, 4);
        let group = IpAddress::Ipv4(group_address);
        iface.join_multicast_group_on_device(group, 1).unwrap();

        let mut joined = UdpSocket::new(udp_buffer(1), udp_buffer(0));
        joined.bind(LOCAL_PORT).unwrap();
        let joined_handle = sockets.add(joined);
        let mut default = UdpSocket::new(udp_buffer(1), udp_buffer(0));
        default.bind(LOCAL_PORT).unwrap();
        let default_handle = sockets.add(default);
        assert!(
            sockets
                .get_mut::<UdpSocket<'_>>(default_handle)
                .multicast_all()
        );
        let mut bound_to_unicast = UdpSocket::new(udp_buffer(1), udp_buffer(0));
        bound_to_unicast
            .bind(crate::wire::IpListenEndpoint {
                addr: Some(IpAddress::Ipv4(Ipv4Address::new(10, 0, 2, 15))),
                port: LOCAL_PORT,
            })
            .unwrap();
        let bound_handle = sockets.add(bound_to_unicast);
        sockets
            .get_mut::<UdpSocket<'_>>(joined_handle)
            .join_multicast_group(group, 1)
            .unwrap();

        let src_addr = Ipv4Address::new(192, 168, 1, 2);
        let ip_repr = IpRepr::Ipv4(Ipv4Repr {
            src_addr,
            dst_addr: group_address,
            next_header: IpProtocol::Udp,
            payload_len: 8 + PAYLOAD.len(),
            hop_limit: 1,
        });
        let udp_len = (8 + PAYLOAD.len()) as u16;
        let mut udp_bytes = std::vec![0; udp_len as usize];
        {
            let mut packet = UdpPacket::new_unchecked(&mut udp_bytes[..]);
            packet.set_src_port(REMOTE_PORT);
            packet.set_dst_port(LOCAL_PORT);
            packet.set_len(udp_len);
            packet.set_checksum(0);
            packet.payload_mut().copy_from_slice(PAYLOAD);
        }

        let mut meta = PacketMeta::default();
        meta.id = 1;
        assert!(
            iface
                .context()
                .process_udp(&mut sockets, meta, false, ip_repr.clone(), &udp_bytes)
                .is_none()
        );
        assert!(sockets.get_mut::<UdpSocket<'_>>(joined_handle).can_recv());
        assert!(
            sockets.get_mut::<UdpSocket<'_>>(default_handle).can_recv(),
            "default IP_MULTICAST_ALL must deliver a group joined by another socket"
        );
        assert!(
            !sockets.get_mut::<UdpSocket<'_>>(bound_handle).can_recv(),
            "a socket bound to a unicast address does not match a multicast destination"
        );

        assert_eq!(
            sockets
                .get_mut::<UdpSocket<'_>>(joined_handle)
                .recv()
                .unwrap()
                .0,
            PAYLOAD
        );
        assert_eq!(
            sockets
                .get_mut::<UdpSocket<'_>>(default_handle)
                .recv()
                .unwrap()
                .0,
            PAYLOAD
        );
        sockets
            .get_mut::<UdpSocket<'_>>(default_handle)
            .set_multicast_all(false);
        assert!(
            !sockets
                .get_mut::<UdpSocket<'_>>(default_handle)
                .multicast_all()
        );

        assert!(
            iface
                .context()
                .process_udp(&mut sockets, meta, false, ip_repr, &udp_bytes)
                .is_none()
        );
        assert!(sockets.get_mut::<UdpSocket<'_>>(joined_handle).can_recv());
        assert!(
            !sockets.get_mut::<UdpSocket<'_>>(default_handle).can_recv(),
            "IP_MULTICAST_ALL=0 restricts delivery to this socket's memberships"
        );
        assert!(!sockets.get_mut::<UdpSocket<'_>>(bound_handle).can_recv());
    }

    #[test]
    fn loopback_membership_does_not_keep_ethernet_igmp_reference() {
        let (mut iface, ..) = setup(Medium::Ip);
        let group = IpAddress::Ipv4(Ipv4Address::new(239, 1, 2, 7));

        iface.join_multicast_group_on_device(group, 0).unwrap();
        assert!(!iface.inner.multicast.has_multicast_group(group));
        iface.join_multicast_group_on_device(group, 1).unwrap();
        assert!(iface.inner.multicast.has_multicast_group(group));
        iface.leave_multicast_group_on_device(group, 1).unwrap();

        assert!(!iface.inner.multicast.has_multicast_group(group));
        assert!(
            iface
                .inner
                .multicast
                .has_multicast_group_on_device(group, 0)
        );
    }

    #[test]
    fn pending_multicast_join_is_an_interface_poll_deadline() {
        let (mut iface, sockets, _) = setup(Medium::Ip);
        let now = crate::time::Instant::from_millis(7);
        iface
            .join_multicast_group(IpAddress::Ipv4(Ipv4Address::new(239, 1, 2, 5)))
            .unwrap();

        assert_eq!(iface.poll_at(now, &sockets), Some(now));
    }
}
