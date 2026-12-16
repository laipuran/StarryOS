use alloc::{boxed::Box, collections::VecDeque, vec, vec::Vec};

use smoltcp::{
    iface::SocketSet,
    phy::{DeviceCapabilities, Medium, PacketMeta},
    storage::PacketMetadata,
    time::Instant,
    wire::{IpAddress, IpCidr, IpProtocol, IpVersion, Ipv4Packet, Ipv6Packet, TcpPacket},
};

use crate::{
    LISTEN_TABLE,
    consts::{SOCKET_BUFFER_SIZE, STANDARD_MTU},
    device::Device,
};

#[derive(Debug)]
pub struct Rule {
    pub filter: IpCidr,
    pub via: Option<IpAddress>,
    pub dev: usize,
    pub src: IpAddress,
}

impl Rule {
    pub fn new(filter: IpCidr, via: Option<IpAddress>, dev: usize, src: IpAddress) -> Self {
        Self {
            filter,
            via,
            dev,
            src,
        }
    }
}

type PacketBuffer = smoltcp::storage::PacketBuffer<'static, ()>;

// TODO(mivik): optimize
pub struct RouteTable {
    rules: Vec<Rule>,
}
impl RouteTable {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add_rule(&mut self, rule: Rule) {
        let idx = self
            .rules
            .binary_search_by(|it| rule.filter.prefix_len().cmp(&it.filter.prefix_len()))
            .unwrap_or_else(|idx| idx);
        self.rules.insert(idx, rule);
    }

    pub fn lookup(&self, dst: &IpAddress) -> Option<&Rule> {
        self.rules
            .iter()
            .find(|rule| rule.filter.contains_addr(dst))
    }
}

pub struct Router {
    rx_buffer: PacketBuffer,
    tx_buffer: PacketBuffer,
    pub(crate) devices: Vec<Box<dyn Device>>,
    pub(crate) table: RouteTable,
    rx_device_indices: VecDeque<usize>,
}
impl Router {
    pub fn new() -> Self {
        let rx_buffer = PacketBuffer::new(
            vec![PacketMetadata::EMPTY; SOCKET_BUFFER_SIZE],
            vec![0u8; STANDARD_MTU * SOCKET_BUFFER_SIZE],
        );
        let tx_buffer = PacketBuffer::new(
            vec![PacketMetadata::EMPTY; SOCKET_BUFFER_SIZE],
            vec![0u8; STANDARD_MTU * SOCKET_BUFFER_SIZE],
        );
        Self {
            rx_buffer,
            tx_buffer,
            devices: Vec::new(),
            table: RouteTable::new(),
            rx_device_indices: VecDeque::with_capacity(SOCKET_BUFFER_SIZE),
        }
    }

    pub fn add_rule(&mut self, rule: Rule) {
        self.table.add_rule(rule);
    }

    pub fn add_device(&mut self, device: Box<dyn Device>) -> usize {
        self.devices.push(device);
        self.devices.len() - 1
    }

    pub fn poll(&mut self, timestamp: Instant) {
        for (device_index, dev) in self.devices.iter_mut().enumerate() {
            while !self.rx_buffer.is_full() && dev.recv(&mut self.rx_buffer, timestamp) {
                self.rx_device_indices.push_back(device_index);
            }
        }
    }

    pub fn dispatch(&mut self, timestamp: Instant) -> bool {
        let mut poll_next = false;
        while let Ok(((), packet)) = self.tx_buffer.dequeue() {
            match IpVersion::of_packet(packet).expect("got invalid IP packet") {
                IpVersion::Ipv4 => {
                    let packet = smoltcp::wire::Ipv4Packet::new_checked(packet)
                        .expect("got invalid IPv4 packet");
                    let dst_addr = IpAddress::Ipv4(packet.dst_addr());
                    if packet.dst_addr().is_broadcast() {
                        let buf = packet.into_inner();
                        for dev in &mut self.devices {
                            poll_next |= dev.send(dst_addr, buf, timestamp);
                        }
                    } else {
                        let Some(rule) = self.table.lookup(&dst_addr) else {
                            warn!("No route found for destination: {}", dst_addr);
                            continue;
                        };
                        let device_index = rule.dev;
                        assert_eq!(rule.src, IpAddress::Ipv4(packet.src_addr()));

                        let is_multicast = packet.dst_addr().is_multicast();
                        let loopback = is_multicast && packet.next_header() != IpProtocol::Igmp;
                        let next_hop = if is_multicast {
                            dst_addr
                        } else {
                            rule.via.unwrap_or(dst_addr)
                        };
                        let buf = packet.into_inner();
                        if loopback && !self.rx_buffer.is_full() {
                            if let Ok(local_packet) = self.rx_buffer.enqueue(buf.len(), ()) {
                                local_packet.copy_from_slice(buf);
                                self.rx_device_indices.push_back(device_index);
                                poll_next = true;
                            }
                        }
                        let dev = &mut self.devices[device_index];
                        poll_next |= dev.send(next_hop, buf, timestamp);
                    }
                }
                IpVersion::Ipv6 => {
                    let packet = smoltcp::wire::Ipv6Packet::new_checked(packet)
                        .expect("got invalid IPv6 packet");
                    let dst_addr = IpAddress::Ipv6(packet.dst_addr());
                    if packet.dst_addr().is_multicast() {
                        let buf = packet.into_inner();
                        for dev in &mut self.devices {
                            poll_next |= dev.send(dst_addr, buf, timestamp);
                        }
                    } else {
                        let Some(rule) = self.table.lookup(&dst_addr) else {
                            warn!("No route found for destination: {}", dst_addr);
                            continue;
                        };
                        assert_eq!(rule.src, IpAddress::Ipv6(packet.src_addr()));

                        let next_hop = rule.via.unwrap_or(dst_addr);
                        let dev = &mut self.devices[rule.dev];
                        poll_next |= dev.send(next_hop, packet.into_inner(), timestamp);
                    }
                }
            }
        }
        poll_next
    }
}

pub struct TxToken<'a>(&'a mut PacketBuffer);

impl smoltcp::phy::TxToken for TxToken<'_> {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        f(self
            .0
            .enqueue(len, ())
            .expect("This was checked before creating the TxToken"))
    }
}

fn snoop_tcp_packet(buf: &[u8], sockets: &mut SocketSet<'_>) {
    let (protocol, src_addr, dst_addr, payload) = match IpVersion::of_packet(buf).unwrap() {
        IpVersion::Ipv4 => {
            let packet = Ipv4Packet::new_unchecked(buf);
            (
                packet.next_header(),
                IpAddress::Ipv4(packet.src_addr()),
                IpAddress::Ipv4(packet.dst_addr()),
                packet.payload(),
            )
        }
        IpVersion::Ipv6 => {
            let packet = Ipv6Packet::new_unchecked(buf);
            (
                packet.next_header(),
                IpAddress::Ipv6(packet.src_addr()),
                IpAddress::Ipv6(packet.dst_addr()),
                packet.payload(),
            )
        }
    };
    if protocol == IpProtocol::Tcp {
        let Ok(tcp_packet) = TcpPacket::new_checked(payload) else {
            return;
        };
        let src_addr = (src_addr, tcp_packet.src_port()).into();
        let dst_addr = (dst_addr, tcp_packet.dst_port()).into();
        let is_first = tcp_packet.syn() && !tcp_packet.ack();
        if is_first {
            LISTEN_TABLE.incoming_tcp_packet(src_addr, dst_addr, sockets);
        }
    }
}

pub struct RxToken<'a>(&'a [u8], u32);

impl<'a> smoltcp::phy::RxToken for RxToken<'a> {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        f(self.0)
    }

    fn meta(&self) -> PacketMeta {
        let mut meta = PacketMeta::default();
        meta.id = self.1;
        meta
    }

    fn preprocess(&self, sockets: &mut SocketSet) {
        snoop_tcp_packet(self.0, sockets);
    }
}

impl smoltcp::phy::Device for Router {
    type RxToken<'a> = RxToken<'a>;
    type TxToken<'a> = TxToken<'a>;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        if self.tx_buffer.is_full() {
            return None;
        }

        let ((), packet) = self.rx_buffer.dequeue().ok()?;
        let device_index = self
            .rx_device_indices
            .pop_front()
            .expect("each queued packet has an ingress device");
        Some((
            RxToken(packet, device_index as u32),
            TxToken(&mut self.tx_buffer),
        ))
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        if self.tx_buffer.is_full() {
            None
        } else {
            Some(TxToken(&mut self.tx_buffer))
        }
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ip;
        caps.max_transmission_unit = STANDARD_MTU;
        caps.max_burst_size = Some(SOCKET_BUFFER_SIZE);
        caps
    }
}
#[cfg(test)]
mod tests {
    use alloc::{boxed::Box, sync::Arc, vec};
    use core::{
        sync::atomic::{AtomicUsize, Ordering},
        task::Waker,
    };

    use smoltcp::{
        iface::{Config, Interface, SocketSet},
        phy::ChecksumCapabilities,
        socket::udp::{
            PacketBuffer as UdpPacketBuffer, PacketMetadata as UdpPacketMetadata,
            Socket as UdpSocket,
        },
        storage::PacketBuffer,
        time::Instant,
        wire::{
            HardwareAddress, IpAddress, IpCidr, IpProtocol, IpRepr, Ipv4Address, Ipv4Cidr,
            Ipv4Repr, UdpPacket,
        },
    };

    use super::{Router, Rule};
    use crate::device::Device;

    struct TestDevice(Option<Arc<AtomicUsize>>);

    impl Device for TestDevice {
        fn name(&self) -> &str {
            "test"
        }

        fn recv(&mut self, _buffer: &mut PacketBuffer<'_, ()>, _timestamp: Instant) -> bool {
            false
        }

        fn send(&mut self, _next_hop: IpAddress, _packet: &[u8], _timestamp: Instant) -> bool {
            if let Some(sends) = &self.0 {
                sends.fetch_add(1, Ordering::Relaxed);
            }
            false
        }

        fn register_waker(&self, _waker: &Waker) {}
    }

    #[test]
    fn outgoing_multicast_is_looped_back_to_a_joined_udp_socket() {
        const LOCAL_PORT: u16 = 53;
        const REMOTE_PORT: u16 = 49_500;
        const PAYLOAD: &[u8] = b"local-multicast";

        let local_address = Ipv4Address::new(10, 0, 2, 15);
        let group_address = Ipv4Address::new(239, 1, 2, 6);
        let group = IpAddress::Ipv4(group_address);
        let mut router = Router::new();
        router.add_device(Box::new(TestDevice(None)));
        let physical_sends = Arc::new(AtomicUsize::new(0));
        router.add_device(Box::new(TestDevice(Some(physical_sends.clone()))));
        router.add_rule(Rule::new(
            IpCidr::Ipv4(Ipv4Cidr::new(group_address, 32)),
            None,
            1,
            IpAddress::Ipv4(local_address),
        ));

        let timestamp = Instant::from_millis(10);
        let mut iface = Interface::new(Config::new(HardwareAddress::Ip), &mut router, timestamp);
        iface.update_ip_addrs(|addrs| {
            addrs.push(Ipv4Cidr::new(local_address, 24).into()).unwrap();
        });
        iface.join_multicast_group_on_device(group, 1).unwrap();

        let mut sockets = SocketSet::new(vec![]);
        let mut socket = UdpSocket::new(
            UdpPacketBuffer::new(vec![UdpPacketMetadata::EMPTY; 2], vec![0; 64]),
            UdpPacketBuffer::new(vec![UdpPacketMetadata::EMPTY; 1], vec![0; 64]),
        );
        socket.bind(LOCAL_PORT).unwrap();
        socket.join_multicast_group(group, 1).unwrap();
        let handle = sockets.add(socket);

        let udp_len = (8 + PAYLOAD.len()) as u16;
        let mut packet = vec![0; 20 + udp_len as usize];
        {
            let mut udp = UdpPacket::new_unchecked(&mut packet[20..]);
            udp.set_src_port(REMOTE_PORT);
            udp.set_dst_port(LOCAL_PORT);
            udp.set_len(udp_len);
            udp.set_checksum(0);
            udp.payload_mut().copy_from_slice(PAYLOAD);
        }
        IpRepr::Ipv4(Ipv4Repr {
            src_addr: local_address,
            dst_addr: group_address,
            next_header: IpProtocol::Udp,
            payload_len: udp_len as usize,
            hop_limit: 1,
        })
        .emit(&mut packet, &ChecksumCapabilities::default());

        router
            .tx_buffer
            .enqueue(packet.len(), ())
            .unwrap()
            .copy_from_slice(&packet);
        assert!(router.dispatch(timestamp));
        assert_eq!(physical_sends.load(Ordering::Relaxed), 1);
        iface.poll_ingress_single(timestamp, &mut router, &mut sockets);

        let (received, _) = sockets
            .get_mut::<UdpSocket<'_>>(handle)
            .recv()
            .expect("the local multicast copy reaches the joined socket");
        assert_eq!(received, PAYLOAD);
    }
}
