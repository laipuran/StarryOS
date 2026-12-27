// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::{boxed::Box, collections::VecDeque, vec::Vec};
use core::{
    ops::DerefMut,
    sync::atomic::{AtomicBool, Ordering},
};

use axerrno::{AxError, AxResult};
use axsync::spin::SpinNoIrq;
use smoltcp::{
    iface::{SocketHandle, SocketSet},
    socket::tcp::{self, State},
    wire::{IpEndpoint, IpListenEndpoint},
};

use crate::{
    SOCKET_SET,
    consts::LISTEN_QUEUE_SIZE,
};

const PORT_NUM: usize = 65536;

struct ListenTableEntryInner {
    listen_endpoint: IpListenEndpoint,
    syn_queue: VecDeque<SocketHandle>,
}

impl ListenTableEntryInner {
    pub fn new(listen_endpoint: IpListenEndpoint) -> Self {
        Self {
            listen_endpoint,
            syn_queue: VecDeque::with_capacity(LISTEN_QUEUE_SIZE),
        }
    }
}

impl Drop for ListenTableEntryInner {
    fn drop(&mut self) {
        for &handle in &self.syn_queue {
            SOCKET_SET.remove(handle);
        }
    }
}

type ListenTableEntry = SpinNoIrq<Option<Box<ListenTableEntryInner>>>;

pub struct ListenTable {
    tcp: Box<[ListenTableEntry]>,
    accept_wake: axpoll::PollSet,
    pending_ports: SpinNoIrq<Vec<u16>>,
    has_pending: AtomicBool,
}

impl ListenTable {
    pub fn new() -> Self {
        let tcp = unsafe {
            let mut buf = Box::new_uninit_slice(PORT_NUM);
            for i in 0..PORT_NUM {
                buf[i].write(SpinNoIrq::new(None));
            }
            buf.assume_init()
        };
        Self {
            tcp,
            accept_wake: axpoll::PollSet::new(),
            pending_ports: SpinNoIrq::new(Vec::new()),
            has_pending: AtomicBool::new(false),
        }
    }

    pub fn register_accept_waker(&self, waker: &core::task::Waker) {
        self.accept_wake.register(waker);
    }

    pub fn unregister_accept_waker(&self, waker: &core::task::Waker) {
        self.accept_wake.unregister(waker);
    }

    /// Wake accept waiters when a pending child reaches Established or Closed,
    /// not only when its initial SYN is queued.
    pub fn wake_accept_ready(&self, sockets: &SocketSet<'_>) {
        if !self.has_pending.load(Ordering::Acquire) {
            return;
        }
        let mut wake = false;
        let mut pending = self.pending_ports.lock();
        pending.retain(|&port| {
            let guard = self.listen_entry(port).lock();
            let Some(entry) = guard.as_ref() else {
                return false;
            };
            if entry.syn_queue.is_empty() {
                return false;
            }
            if entry
                .syn_queue
                .iter()
                .any(|&handle| is_connected(sockets, handle))
            {
                wake = true;
            }
            true
        });
        if pending.is_empty() {
            self.has_pending.store(false, Ordering::Release);
        }
        drop(pending);
        if wake {
            self.accept_wake.wake();
        }
    }

    pub fn can_listen(&self, port: u16) -> bool {
        self.tcp[port as usize].lock().is_none()
    }

    pub fn listen(&self, listen_endpoint: IpListenEndpoint) -> AxResult {
        let port = listen_endpoint.port;
        assert_ne!(port, 0);
        let candidate = Box::new(ListenTableEntryInner::new(listen_endpoint));
        let mut entry = self.tcp[port as usize].lock();
        if entry.is_none() {
            *entry = Some(candidate);
            Ok(())
        } else {
            drop(entry);
            drop(candidate);
            warn!("socket already listening on port {port}");
            Err(AxError::AddrInUse)
        }
    }

    pub fn unlisten(&self, port: u16) {
        debug!("TCP socket unlisten on {}", port);
        // Removing pending sockets acquires the socket-set lock, so drop the
        // detached entry after releasing the listener lock.
        let entry = self.listen_entry(port).lock().take();
        drop(entry);
        let mut pending = self.pending_ports.lock();
        pending.retain(|&p| p != port);
        if pending.is_empty() {
            self.has_pending.store(false, Ordering::Release);
        }
    }

    fn listen_entry(&self, port: u16) -> &ListenTableEntry {
        &self.tcp[port as usize]
    }

    pub fn can_accept(&self, port: u16) -> AxResult<bool> {
        let sockets = SOCKET_SET.inner.lock();
        if let Some(entry) = self.listen_entry(port).lock().as_ref() {
            Ok(entry
                .syn_queue
                .iter()
                .any(|&handle| is_connected(&sockets, handle)))
        } else {
            warn!("accept before listen");
            Err(AxError::InvalidInput)
        }
    }

    pub fn accept(&self, port: u16) -> AxResult<SocketHandle> {
        let mut sockets = SOCKET_SET.inner.lock();
        let mut table = self.listen_entry(port).lock();
        let Some(entry) = table.deref_mut() else {
            warn!("accept before listen");
            return Err(AxError::InvalidInput);
        };

        let syn_queue: &mut VecDeque<SocketHandle> = &mut entry.syn_queue;
        let idx = syn_queue
            .iter()
            .enumerate()
            .find_map(|(idx, &handle)| is_connected(&sockets, handle).then_some(idx))
            .ok_or(AxError::WouldBlock)?; // wait for connection
        if idx > 0 {
            warn!(
                "slow SYN queue enumeration: index = {}, len = {}!",
                idx,
                syn_queue.len()
            );
        }
        let handle = syn_queue.swap_remove_front(idx).unwrap();
        // If the connection is reset, return ConnectionReset error
        // Otherwise, return the handle and the address tuple
        if sockets.get::<tcp::Socket>(handle).state() == State::Closed {
            sockets.remove(handle);
            warn!("accept failed: connection reset");
            Err(AxError::ConnectionReset)
        } else {
            Ok(handle)
        }
    }

    pub fn incoming_tcp_packet(
        &self,
        src: IpEndpoint,
        dst: IpEndpoint,
        sockets: &mut SocketSet<'_>,
    ) {
        // Prepare the child outside the listener-table lock (buffer pool and
        // socket allocation can contend/allocate before the short insertion).
        let mut socket = crate::tcp::new_tcp_socket();
        if let Err(err) = socket.listen(IpListenEndpoint {
            addr: None,
            port: dst.port,
        }) {
            warn!("Failed to listen on port {}: {:?}", dst.port, err);
            return;
        }

        {
            let mut table = self.listen_entry(dst.port).lock();
            let Some(entry) = table.deref_mut() else {
                return;
            };
            // TODO(mivik): accept address check
            if entry.syn_queue.len() >= LISTEN_QUEUE_SIZE {
                // SYN queue is full, drop the packet
                warn!("SYN queue overflow!");
                return;
            }
            let handle = sockets.add(socket);
            debug!(
                "TCP socket {}: prepare for connection {} -> {}",
                handle, src, entry.listen_endpoint
            );
            entry.syn_queue.push_back(handle);
        }
        {
            let mut pending = self.pending_ports.lock();
            if !pending.contains(&dst.port) {
                pending.push(dst.port);
            }
        }
        self.has_pending.store(true, Ordering::Release);
        self.accept_wake.wake();
    }
}

fn is_connected(sockets: &SocketSet<'_>, handle: SocketHandle) -> bool {
    !matches!(
        sockets.get::<tcp::Socket>(handle).state(),
        State::Listen | State::SynReceived,
    )
}
