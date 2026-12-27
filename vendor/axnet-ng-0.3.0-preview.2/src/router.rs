// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::{boxed::Box, collections::VecDeque, vec::Vec};
use core::cell::RefCell;

use smoltcp::{
    iface::SocketSet,
    phy::{DeviceCapabilities, Medium, PacketMeta},
    time::Instant,
    wire::{IpAddress, IpCidr, IpProtocol, IpVersion, Ipv4Packet, Ipv6Packet, TcpPacket},
};

use crate::{
    LISTEN_TABLE,
    consts::{SOCKET_BUFFER_SIZE, STANDARD_MTU},
    device::{Device, Frame},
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

// TODO(mivik): optimize
pub struct RouteTable {
    rules: Vec<Rule>,
}
impl RouteTable {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add_rule(&mut self, rule: Rule) {
        // Longest prefix first so a direct subnet route wins over the default
        // gateway route in `lookup`.
        self.rules.push(rule);
        self.rules.sort_by(|a, b| {
            b.filter
                .prefix_len()
                .cmp(&a.filter.prefix_len())
        });
    }

    pub fn lookup(&self, dst: &IpAddress) -> Option<&Rule> {
        self.rules
            .iter()
            .find(|rule| rule.filter.contains_addr(dst))
    }
}

const RX_QUEUE_MAX: usize = SOCKET_BUFFER_SIZE * 4;
const BUFFER_POOL_MAX: usize = SOCKET_BUFFER_SIZE / 2;

fn recycle_buffer(pool: &RefCell<Vec<Vec<u8>>>, data: Vec<u8>) {
    let mut pool = pool.borrow_mut();
    if pool.len() < BUFFER_POOL_MAX {
        pool.push(data);
    }
}

pub struct Router {
    pub(crate) devices: Vec<Box<dyn Device>>,
    pub(crate) table: RouteTable,
    rx_queue: VecDeque<(Frame, usize)>,
    tx_pending: VecDeque<Frame>,
    pool: RefCell<Vec<Vec<u8>>>,
}

impl Router {
    pub fn new() -> Self {
        Self {
            devices: Vec::new(),
            table: RouteTable::new(),
            rx_queue: VecDeque::new(),
            tx_pending: VecDeque::new(),
            pool: RefCell::new(Vec::new()),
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
        for device_index in 0..self.devices.len() {
            while self.rx_queue.len() < RX_QUEUE_MAX {
                let Some(frame) = self.devices[device_index].recv_packet(timestamp) else {
                    break;
                };
                self.rx_queue.push_back((frame, device_index));
            }
        }
    }

    fn wake_loopback(&self) {
        for dev in &self.devices {
            if dev.is_loopback() {
                dev.wake();
                break;
            }
        }
    }

    pub fn has_pending(&self) -> bool {
        !self.rx_queue.is_empty() || !self.tx_pending.is_empty()
    }

    pub fn deliver_local(&mut self, mut frame: Frame, device_index: usize) -> bool {
        if self.rx_queue.len() >= RX_QUEUE_MAX {
            return false;
        }
        // Local injection has no preceding link header.
        frame.len = frame.len.min(frame.data.len());
        self.rx_queue.push_back((frame, device_index));
        if let Some(dev) = self.devices.get(device_index) {
            if dev.is_loopback() {
                dev.wake();
            } else {
                self.wake_loopback();
            }
        }
        true
    }

    pub fn dispatch(&mut self, timestamp: Instant) -> bool {
        let mut poll_next = false;
        'packets: while let Some(frame) = self.tx_pending.pop_front() {
            let bytes = &frame.data[..frame.len];
            let Ok(version) = IpVersion::of_packet(bytes) else {
                warn!("Dropping malformed IP packet");
                recycle_buffer(&self.pool, frame.data);
                continue 'packets;
            };
            match version {
                IpVersion::Ipv4 => {
                    let Ok(packet) = Ipv4Packet::new_checked(bytes) else {
                        warn!("Dropping malformed IPv4 packet");
                        recycle_buffer(&self.pool, frame.data);
                        continue 'packets;
                    };
                    let (dst_addr, src_addr, is_broadcast, is_multicast, next_header) = {
                        let dst = packet.dst_addr();
                        (
                            IpAddress::Ipv4(dst),
                            IpAddress::Ipv4(packet.src_addr()),
                            dst.is_broadcast(),
                            dst.is_multicast(),
                            packet.next_header(),
                        )
                    };

                    if is_broadcast {
                        let loopback_dev =
                            self.devices.iter().position(|dev| dev.is_loopback());
                        if loopback_dev.is_some() && self.rx_queue.len() >= RX_QUEUE_MAX {
                            self.tx_pending.push_front(frame);
                            return true;
                        }
                        for device_index in 0..self.devices.len() {
                            if Some(device_index) == loopback_dev {
                                continue;
                            }
                            poll_next |= self.devices[device_index].send(
                                dst_addr,
                                &frame.data[..frame.len],
                                timestamp,
                            );
                        }
                        if let Some(device_index) = loopback_dev {
                            self.rx_queue.push_back((frame, device_index));
                            self.wake_loopback();
                            poll_next = true;
                        } else {
                            recycle_buffer(&self.pool, frame.data);
                        }
                        continue 'packets;
                    }

                    let Some(rule) = self.table.lookup(&dst_addr) else {
                        warn!("No route found for destination: {}", dst_addr);
                        recycle_buffer(&self.pool, frame.data);
                        continue 'packets;
                    };
                    if rule.src != src_addr {
                        warn!(
                            "Dropping IPv4 packet with mismatched source {} (route expects {})",
                            src_addr, rule.src
                        );
                        recycle_buffer(&self.pool, frame.data);
                        continue 'packets;
                    }
                    let device_index = rule.dev;

                    let loopback_copy = is_multicast && next_header != IpProtocol::Igmp;
                    let next_hop = if is_multicast {
                        dst_addr
                    } else {
                        rule.via.unwrap_or(dst_addr)
                    };

                    if loopback_copy {
                        if self.rx_queue.len() >= RX_QUEUE_MAX {
                            self.tx_pending.push_front(frame);
                            return true;
                        }
                        let device_loopback = self.devices[device_index].is_loopback();
                        if !device_loopback {
                            let _ = self.devices[device_index].send(
                                next_hop,
                                &frame.data[..frame.len],
                                timestamp,
                            );
                        }
                        self.rx_queue.push_back((frame, device_index));
                        self.wake_loopback();
                        poll_next = true;
                    } else if self.devices[device_index].is_loopback() {
                        if self.rx_queue.len() >= RX_QUEUE_MAX {
                            self.tx_pending.push_front(frame);
                            return true;
                        }
                        self.rx_queue.push_back((frame, device_index));
                        self.devices[device_index].wake();
                        poll_next = true;
                    } else {
                        poll_next |= self.devices[device_index].send(
                            next_hop,
                            &frame.data[..frame.len],
                            timestamp,
                        );
                        recycle_buffer(&self.pool, frame.data);
                    }
                }
                IpVersion::Ipv6 => {
                    let Ok(packet) = Ipv6Packet::new_checked(bytes) else {
                        warn!("Dropping malformed IPv6 packet");
                        recycle_buffer(&self.pool, frame.data);
                        continue 'packets;
                    };
                    let (dst_addr, src_addr, is_multicast) = {
                        let dst = packet.dst_addr();
                        (
                            IpAddress::Ipv6(dst),
                            IpAddress::Ipv6(packet.src_addr()),
                            dst.is_multicast(),
                        )
                    };
                    if is_multicast {
                        let loopback_dev =
                            self.devices.iter().position(|dev| dev.is_loopback());
                        if loopback_dev.is_some() && self.rx_queue.len() >= RX_QUEUE_MAX {
                            self.tx_pending.push_front(frame);
                            return true;
                        }
                        for device_index in 0..self.devices.len() {
                            if Some(device_index) == loopback_dev {
                                continue;
                            }
                            poll_next |= self.devices[device_index].send(
                                dst_addr,
                                &frame.data[..frame.len],
                                timestamp,
                            );
                        }
                        if let Some(device_index) = loopback_dev {
                            self.rx_queue.push_back((frame, device_index));
                            self.wake_loopback();
                            poll_next = true;
                        } else {
                            recycle_buffer(&self.pool, frame.data);
                        }
                        continue 'packets;
                    }
                    let Some(rule) = self.table.lookup(&dst_addr) else {
                        warn!("No route found for destination: {}", dst_addr);
                        recycle_buffer(&self.pool, frame.data);
                        continue 'packets;
                    };
                    if rule.src != src_addr {
                        warn!(
                            "Dropping IPv6 packet with mismatched source {} (route expects {})",
                            src_addr, rule.src
                        );
                        recycle_buffer(&self.pool, frame.data);
                        continue 'packets;
                    }
                    let next_hop = rule.via.unwrap_or(dst_addr);
                    let device_index = rule.dev;
                    if self.devices[device_index].is_loopback() {
                        if self.rx_queue.len() >= RX_QUEUE_MAX {
                            self.tx_pending.push_front(frame);
                            return true;
                        }
                        self.rx_queue.push_back((frame, device_index));
                        self.devices[device_index].wake();
                        poll_next = true;
                    } else {
                        poll_next |= self.devices[device_index].send(
                            next_hop,
                            &frame.data[..frame.len],
                            timestamp,
                        );
                        recycle_buffer(&self.pool, frame.data);
                    }
                }
            }
        }
        poll_next
    }
}

pub struct TxToken<'a> {
    pool: &'a RefCell<Vec<Vec<u8>>>,
    pending: &'a mut VecDeque<Frame>,
}

impl smoltcp::phy::TxToken for TxToken<'_> {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut data = self.pool.borrow_mut().pop().unwrap_or_default();
        if data.len() < len {
            data.resize(len, 0);
        }
        let result = f(&mut data[..len]);
        self.pending.push_back(Frame { data, len });
        result
    }
}

fn snoop_tcp_packet(buf: &[u8], sockets: &mut SocketSet<'_>) {
    let Ok(version) = IpVersion::of_packet(buf) else {
        return;
    };
    let (protocol, src_addr, dst_addr, payload) = match version {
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

pub struct RxToken<'a> {
    frame: Frame,
    device: u32,
    pool: &'a RefCell<Vec<Vec<u8>>>,
}

impl smoltcp::phy::RxToken for RxToken<'_> {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        let result = f(&self.frame.data[..self.frame.len]);
        recycle_buffer(self.pool, self.frame.data);
        result
    }

    fn meta(&self) -> PacketMeta {
        let mut meta = PacketMeta::default();
        meta.id = self.device;
        meta
    }

    fn preprocess(&self, sockets: &mut SocketSet) {
        snoop_tcp_packet(&self.frame.data[..self.frame.len], sockets);
    }
}

impl smoltcp::phy::Device for Router {
    type RxToken<'a> = RxToken<'a>;
    type TxToken<'a> = TxToken<'a>;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        if self.tx_pending.len() >= SOCKET_BUFFER_SIZE {
            return None;
        }
        let (frame, device_index) = self.rx_queue.pop_front()?;
        Some((
            RxToken {
                frame,
                device: device_index as u32,
                pool: &self.pool,
            },
            TxToken {
                pool: &self.pool,
                pending: &mut self.tx_pending,
            },
        ))
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        if self.tx_pending.len() >= SOCKET_BUFFER_SIZE {
            None
        } else {
            Some(TxToken {
                pool: &self.pool,
                pending: &mut self.tx_pending,
            })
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
        time::Instant,
        wire::{
            HardwareAddress, IpAddress, IpCidr, IpProtocol, IpRepr, Ipv4Address, Ipv4Cidr,
            Ipv4Repr, UdpPacket,
        },
    };

    use super::{Router, Rule};
    use crate::device::{Device, Frame};

    struct TestDevice(Option<Arc<AtomicUsize>>);

    impl Device for TestDevice {
        fn name(&self) -> &str {
            "test"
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

        router.tx_pending.push_back(Frame::new(packet));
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
