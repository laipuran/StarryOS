// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::{boxed::Box, sync::Arc, vec::Vec};
use core::{
    sync::atomic::{AtomicUsize, Ordering},
    task::{Context, Waker},
};

use async_channel::TryRecvError;
use async_trait::async_trait;
use axerrno::{AxError, AxResult};
use axio::{Read, Write};
use axpoll::{IoEvents, PollSet, Pollable};
use axsync::Mutex;
use spin::RwLock;

use crate::{
    CMsgData, RecvFlags, RecvOptions, SendFlags, SendOptions, SocketAddrEx,
    general::GeneralOptions,
    options::{Configurable, GetSocketOption, SetSocketOption, UnixCredentials},
    unix::{Transport, TransportOps, UnixSocketAddr, with_slot},
};

struct Packet {
    data: Vec<u8>,
    cmsg: Vec<CMsgData>,
    sender: UnixSocketAddr,
    cost: usize,
}

// Linux accounts each queued datagram with skb overhead against the socket
// send buffer (278 one-byte datagrams with the default 212992-byte budget).
const DGRAM_OVERHEAD: usize = 768;
const DGRAM_BUF_SIZE: usize = 212_992;

fn try_reserve(queued: &AtomicUsize, cost: usize) -> bool {
    let mut current = queued.load(Ordering::Relaxed);
    loop {
        if current + cost > DGRAM_BUF_SIZE {
            return false;
        }
        match queued.compare_exchange_weak(
            current,
            current + cost,
            Ordering::AcqRel,
            Ordering::Relaxed,
        ) {
            Ok(_) => return true,
            Err(actual) => current = actual,
        }
    }
}

fn release(queued: &AtomicUsize, cost: usize) {
    queued.fetch_sub(cost, Ordering::AcqRel);
}

struct RecvQueue {
    rx: async_channel::Receiver<Packet>,
    poll: Arc<PollSet>,
    queued: Arc<AtomicUsize>,
}

impl RecvQueue {
    /// Drop the receiver first so blocked senders observe the closed channel
    /// when they wake, then notify them instead of leaving them asleep.
    fn close(self) {
        let RecvQueue { rx, poll, queued } = self;
        drop(rx);
        drop(queued);
        poll.wake();
    }
}

#[derive(Clone)]
struct Channel {
    data_tx: async_channel::Sender<Packet>,
    poll_update: Arc<PollSet>,
    queued: Arc<AtomicUsize>,
}

impl Channel {
    fn has_space(&self) -> bool {
        self.queued.load(Ordering::Relaxed) + DGRAM_OVERHEAD <= DGRAM_BUF_SIZE
    }
}

pub struct Bind {
    data_tx: async_channel::Sender<Packet>,
    poll_update: Arc<PollSet>,
    queued: Arc<AtomicUsize>,
}
impl Bind {
    fn connect(&self) -> Channel {
        Channel {
            data_tx: self.data_tx.clone(),
            poll_update: self.poll_update.clone(),
            queued: self.queued.clone(),
        }
    }
}

struct QueueWaiter<'a> {
    poll: &'a PollSet,
}

impl Pollable for QueueWaiter<'_> {
    fn poll(&self) -> IoEvents {
        IoEvents::OUT
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        if events.contains(IoEvents::OUT) {
            self.poll.register(context.waker());
        }
    }

    fn unregister(&self, waker: &Waker, events: IoEvents) {
        if events.contains(IoEvents::OUT) {
            self.poll.unregister(waker);
        }
    }
}

/// Datagram transport for Unix domain sockets.
pub struct DgramTransport {
    data_rx: Mutex<Option<RecvQueue>>,
    connected: RwLock<Option<Channel>>,
    local_addr: RwLock<UnixSocketAddr>,
    poll_state: Arc<PollSet>,
    general: GeneralOptions,
    pid: u32,
}
impl DgramTransport {
    /// Create a new unconnected datagram transport.
    pub fn new(pid: u32) -> Self {
        DgramTransport {
            data_rx: Mutex::new(None),
            connected: RwLock::new(None),
            local_addr: RwLock::new(UnixSocketAddr::Unnamed),
            poll_state: Arc::default(),
            general: GeneralOptions::local_only(),
            pid,
        }
    }

    fn new_connected(data_rx: RecvQueue, connected: Channel, pid: u32) -> Self {
        DgramTransport {
            data_rx: Mutex::new(Some(data_rx)),
            connected: RwLock::new(Some(connected)),
            local_addr: RwLock::new(UnixSocketAddr::Unnamed),
            poll_state: Arc::default(),
            general: GeneralOptions::local_only(),
            pid,
        }
    }

    /// Create a connected pair of datagram transports.
    pub fn new_pair(pid: u32) -> (Self, Self) {
        let (tx1, rx1) = async_channel::unbounded();
        let (tx2, rx2) = async_channel::unbounded();
        let poll1 = Arc::new(PollSet::new());
        let poll2 = Arc::new(PollSet::new());
        let queued1 = Arc::new(AtomicUsize::new(0));
        let queued2 = Arc::new(AtomicUsize::new(0));
        let transport1 = DgramTransport::new_connected(
            RecvQueue {
                rx: rx1,
                poll: poll1.clone(),
                queued: queued1.clone(),
            },
            Channel {
                data_tx: tx2,
                poll_update: poll2.clone(),
                queued: queued2.clone(),
            },
            pid,
        );
        let transport2 = DgramTransport::new_connected(
            RecvQueue {
                rx: rx2,
                poll: poll2.clone(),
                queued: queued2,
            },
            Channel {
                data_tx: tx1,
                poll_update: poll1,
                queued: queued1,
            },
            pid,
        );
        (transport1, transport2)
    }
}

impl Configurable for DgramTransport {
    fn get_option_inner(&self, opt: &mut GetSocketOption) -> AxResult<bool> {
        use GetSocketOption as O;

        if self.general.get_option_inner(opt)? {
            return Ok(true);
        }

        match opt {
            O::PassCredentials(_) => {}
            O::PeerCredentials(cred) => {
                // Datagram sockets are stateless and do not have a peer, so we
                // return the credentials of the process that created the
                // socket.
                **cred = UnixCredentials::new(self.pid);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn set_option_inner(&self, opt: SetSocketOption) -> AxResult<bool> {
        use SetSocketOption as O;

        if self.general.set_option_inner(opt)? {
            return Ok(true);
        }

        match opt {
            O::PassCredentials(_) => {}
            _ => return Ok(false),
        }
        Ok(true)
    }
}
#[async_trait]
impl TransportOps for DgramTransport {
    fn bind(&self, slot: &super::BindSlot, local_addr: &UnixSocketAddr) -> AxResult {
        let mut slot = slot.dgram.lock();
        if slot.is_some() {
            return Err(AxError::AddrInUse);
        }
        let mut guard = self.data_rx.lock();
        if guard.is_some() {
            return Err(AxError::InvalidInput);
        }
        let (tx, rx) = async_channel::unbounded();
        let poll_update = Arc::new(PollSet::new());
        let queued = Arc::new(AtomicUsize::new(0));
        *slot = Some(Bind {
            data_tx: tx,
            poll_update: poll_update.clone(),
            queued: queued.clone(),
        });
        *guard = Some(RecvQueue {
            rx,
            poll: poll_update,
            queued,
        });
        self.local_addr.write().clone_from(local_addr);
        drop(guard);
        drop(slot);
        self.poll_state.wake();
        Ok(())
    }

    fn connect(&self, slot: &super::BindSlot, _local_addr: &UnixSocketAddr) -> AxResult {
        let mut guard = self.connected.write();
        if guard.is_some() {
            return Err(AxError::AlreadyConnected);
        }
        *guard = Some(
            slot.dgram
                .lock()
                .as_ref()
                .ok_or(AxError::NotConnected)?
                .connect(),
        );
        drop(guard);
        self.poll_state.wake();
        Ok(())
    }

    async fn accept(&self) -> AxResult<(Transport, UnixSocketAddr)> {
        Err(AxError::InvalidInput)
    }

    fn send(&self, mut src: impl Read, options: SendOptions) -> AxResult<usize> {
        let mut message = Vec::new();
        src.read_to_end(&mut message)?;
        let len = message.len();
        let cost = len.saturating_add(DGRAM_OVERHEAD);
        if cost > DGRAM_BUF_SIZE {
            return Err(AxError::NoMemory);
        }
        let mut packet = Some(Packet {
            data: message,
            cmsg: options.cmsg,
            sender: self.local_addr.read().clone(),
            cost,
        });

        let channel = if let Some(addr) = options.to {
            let addr = addr.into_unix()?;
            with_slot(&addr, |slot| {
                let bind = slot.dgram.lock();
                bind.as_ref()
                    .map(Bind::connect)
                    .ok_or(AxError::NotConnected)
            })?
        } else if let Some(chan) = self.connected.read().as_ref() {
            chan.clone()
        } else {
            return Err(AxError::NotConnected);
        };

        let waiter = QueueWaiter {
            poll: &channel.poll_update,
        };
        let force_nonblock = options.flags.contains(SendFlags::DONTWAIT);
        self.general.send_poller_with(&waiter, force_nonblock, || {
            if channel.data_tx.is_closed() {
                return Err(AxError::BrokenPipe);
            }
            if !try_reserve(&channel.queued, cost) {
                return Err(AxError::WouldBlock);
            }
            let packet = packet.take().expect("packet taken after enqueue");
            if channel.data_tx.try_send(packet).is_err() {
                release(&channel.queued, cost);
                return Err(AxError::BrokenPipe);
            }
            channel.poll_update.wake();
            Ok(len)
        })
    }

    fn recv(&self, mut dst: impl Write, mut options: RecvOptions) -> AxResult<usize> {
        let force_nonblock = options.flags.contains(RecvFlags::DONTWAIT);
        self.general.recv_poller_with(self, force_nonblock, move || {
            let packet = {
                let mut guard = self.data_rx.lock();
                let Some(recv) = guard.as_mut() else {
                    return Err(AxError::NotConnected);
                };
                let packet = match recv.rx.try_recv() {
                    Ok(packet) => packet,
                    Err(TryRecvError::Empty) => {
                        return Err(AxError::WouldBlock);
                    }
                    Err(TryRecvError::Closed) => {
                        return Ok(0);
                    }
                };
                release(&recv.queued, packet.cost);
                (packet, recv.poll.clone())
            };
            let (packet, poll) = packet;
            poll.wake();
            let Packet {
                data,
                cmsg,
                sender,
                ..
            } = packet;
            let count = dst.write(&data)?;
            if count < data.len() {
                warn!("UDP message truncated: {} -> {} bytes", data.len(), count);
            }

            if let Some(from) = options.from.as_mut() {
                **from = SocketAddrEx::Unix(sender);
            }
            if let Some(from_set) = options.from_set.as_mut() {
                **from_set = true;
            }
            if let Some(dst) = options.cmsg.as_mut() {
                dst.extend(cmsg);
            }

            Ok(if options.flags.contains(RecvFlags::TRUNCATE) {
                data.len()
            } else {
                count
            })
        })
    }
}

impl Pollable for DgramTransport {
    fn poll(&self) -> IoEvents {
        let mut events = IoEvents::empty();
        if let Some(recv) = self.data_rx.lock().as_ref() {
            events.set(IoEvents::IN, !recv.rx.is_empty());
        }
        if let Some(chan) = self.connected.read().as_ref() {
            events.set(IoEvents::OUT, chan.has_space());
        } else {
            events.set(IoEvents::OUT, true);
        }
        events
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        let rx_poll = if events.contains(IoEvents::IN) {
            self.data_rx.lock().as_ref().map(|recv| recv.poll.clone())
        } else {
            None
        };
        if let Some(poll) = rx_poll {
            poll.register(context.waker());
        }
        let tx_poll = if events.contains(IoEvents::OUT) {
            self.connected
                .read()
                .as_ref()
                .map(|chan| chan.poll_update.clone())
        } else {
            None
        };
        if let Some(poll) = tx_poll {
            poll.register(context.waker());
        }
        self.poll_state.register(context.waker());
    }

    fn unregister(&self, waker: &Waker, events: IoEvents) {
        if events.contains(IoEvents::IN)
            && let Some(recv) = self.data_rx.lock().as_ref()
        {
            recv.poll.unregister(waker);
        }
        if events.contains(IoEvents::OUT)
            && let Some(chan) = self.connected.read().as_ref()
        {
            chan.poll_update.unregister(waker);
        }
        self.poll_state.unregister(waker);
    }
}

impl Drop for DgramTransport {
    fn drop(&mut self) {
        let chan = { self.connected.write().take() };
        if let Some(chan) = chan {
            let poll = chan.poll_update.clone();
            drop(chan);
            poll.wake();
        }
        let recv = { self.data_rx.lock().take() };
        if let Some(recv) = recv {
            recv.close();
        }
        let local_addr = self.local_addr.read().clone();
        super::release_abstract_dgram(&local_addr);
    }
}
