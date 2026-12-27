// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
pub(crate) mod dgram;
pub(crate) mod stream;

use alloc::{boxed::Box, sync::Arc};
use core::task::Context;

use async_trait::async_trait;
use axerrno::{AxError, AxResult};
use axfs_ng::{FS_CONTEXT, OpenOptions};
use axfs_ng_vfs::NodeType;
use axio::{IoBuf, Read, Write};
use axpoll::{IoEvents, Pollable};
use axsync::Mutex;
use axtask::future::{block_on, interruptible};
use enum_dispatch::enum_dispatch;
use hashbrown::HashMap;
use lazy_static::lazy_static;

pub use self::{dgram::DgramTransport, stream::StreamTransport};
use crate::{
    RecvOptions, SendOptions, Shutdown, Socket, SocketAddrEx, SocketOps,
    options::{Configurable, GetSocketOption, SetSocketOption},
};

/// Address for a Unix domain socket.
#[derive(Default, Clone, Debug)]
pub enum UnixSocketAddr {
    /// Unnamed (anonymous) socket.
    #[default]
    Unnamed,
    /// Abstract namespace address.
    Abstract(Arc<[u8]>),
    /// Filesystem path address.
    Path(Arc<str>),
}

/// Abstract transport trait for Unix sockets.
#[async_trait]
#[enum_dispatch]
pub trait TransportOps: Configurable + Pollable + Send + Sync {
    /// Bind the transport to the given address.
    fn bind(&self, slot: &BindSlot, local_addr: &UnixSocketAddr) -> AxResult;
    /// Connect the transport to a remote address.
    fn connect(&self, slot: &BindSlot, local_addr: &UnixSocketAddr) -> AxResult;

    /// Accept an incoming connection, returning the new transport and peer address.
    async fn accept(&self) -> AxResult<(Transport, UnixSocketAddr)>;

    /// Send data through the transport.
    fn send(&self, src: impl Read + IoBuf, options: SendOptions) -> AxResult<usize>;
    /// Receive data from the transport.
    fn recv(&self, dst: impl Write, options: RecvOptions<'_>) -> AxResult<usize>;

    /// Shutdown the transport.
    fn shutdown(&self, _how: Shutdown) -> AxResult {
        Ok(())
    }
}

/// Unix domain transport type (stream or datagram).
#[enum_dispatch(Configurable, TransportOps)]
pub enum Transport {
    /// Stream-oriented transport.
    Stream(StreamTransport),
    /// Datagram-oriented transport.
    Dgram(DgramTransport),
}
impl Pollable for Transport {
    fn poll(&self) -> IoEvents {
        match self {
            Transport::Stream(stream) => stream.poll(),
            Transport::Dgram(dgram) => dgram.poll(),
        }
    }

    fn register(&self, context: &mut core::task::Context<'_>, events: IoEvents) {
        match self {
            Transport::Stream(stream) => stream.register(context, events),
            Transport::Dgram(dgram) => dgram.register(context, events),
        }
    }

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents) {
        match self {
            Transport::Stream(stream) => stream.unregister(waker, events),
            Transport::Dgram(dgram) => dgram.unregister(waker, events),
        }
    }
}

/// Holds binding state for stream and datagram transports at a Unix address.
#[derive(Default)]
pub struct BindSlot {
    stream: Mutex<Option<stream::Bind>>,
    dgram: Mutex<Option<dgram::Bind>>,
}

impl BindSlot {
    fn is_empty(&self) -> bool {
        let stream_empty = self.stream.lock().is_none();
        let dgram_empty = self.dgram.lock().is_none();
        stream_empty && dgram_empty
    }
}

lazy_static! {
    static ref ABSTRACT_BINDS: Mutex<HashMap<Arc<[u8]>, Arc<BindSlot>>> =
        Mutex::new(HashMap::new());
}

/// Keeps a slot alive while an operation uses it, without holding the registry
/// lock across that operation or destruction of its captured values.
struct AbstractSlot {
    name: Arc<[u8]>,
    slot: Option<Arc<BindSlot>>,
}

impl AbstractSlot {
    fn slot(&self) -> &BindSlot {
        self.slot
            .as_deref()
            .expect("abstract bind slot lease is active")
    }

    fn find(name: &Arc<[u8]>) -> Option<Self> {
        let binds = ABSTRACT_BINDS.lock();
        binds.get(name).map(|slot| Self {
            name: name.clone(),
            slot: Some(slot.clone()),
        })
    }

    fn get_or_insert(name: &Arc<[u8]>) -> Self {
        let mut binds = ABSTRACT_BINDS.lock();
        let slot = binds
            .entry(name.clone())
            .or_insert_with(|| Arc::new(BindSlot::default()))
            .clone();
        Self {
            name: name.clone(),
            slot: Some(slot),
        }
    }
}

impl Drop for AbstractSlot {
    fn drop(&mut self) {
        let mut lease = self.slot.take();
        let removed = {
            let mut binds = ABSTRACT_BINDS.lock();
            let is_current = match (lease.as_ref(), binds.get(&self.name)) {
                (Some(lease), Some(slot)) => Arc::ptr_eq(lease, slot),
                _ => false,
            };
            if is_current {
                drop(lease.take());
                let remove = binds.get(&self.name).map_or(false, |slot| {
                    Arc::strong_count(slot) == 1 && slot.is_empty()
                });
                if remove {
                    binds.remove(&self.name)
                } else {
                    None
                }
            } else {
                None
            }
        };
        drop(lease);
        drop(removed);
    }
}

pub(crate) fn with_slot<R>(
    addr: &UnixSocketAddr,
    f: impl FnOnce(&BindSlot) -> AxResult<R>,
) -> AxResult<R> {
    match addr {
        UnixSocketAddr::Unnamed => Err(AxError::InvalidInput),
        UnixSocketAddr::Abstract(name) => {
            let slot = AbstractSlot::find(name).ok_or(AxError::NotFound)?;
            f(slot.slot())
        }
        UnixSocketAddr::Path(path) => {
            let loc = FS_CONTEXT.lock().resolve(path.as_ref())?;
            if loc.metadata()?.node_type != NodeType::Socket {
                return Err(AxError::NotASocket);
            }
            f(loc
                .user_data()
                .get::<BindSlot>()
                .ok_or(AxError::ConnectionRefused)?
                .as_ref())
        }
    }
}

fn with_slot_or_insert<R>(
    addr: &UnixSocketAddr,
    f: impl FnOnce(&BindSlot) -> AxResult<R>,
) -> AxResult<R> {
    match addr {
        UnixSocketAddr::Unnamed => Err(AxError::InvalidInput),
        UnixSocketAddr::Abstract(name) => {
            let slot = AbstractSlot::get_or_insert(name);
            f(slot.slot())
        }
        UnixSocketAddr::Path(path) => {
            let loc = OpenOptions::new()
                .write(true)
                .create(true)
                .node_type(NodeType::Socket)
                .open(&FS_CONTEXT.lock(), path.as_ref())?
                .into_location();
            if loc.metadata()?.node_type != NodeType::Socket {
                return Err(AxError::NotASocket);
            }
            f(loc
                .user_data()
                .get_or_insert_with(BindSlot::default)
                .as_ref())
        }
    }
}

fn take_abstract_bind<R>(
    addr: &UnixSocketAddr,
    take: impl FnOnce(&BindSlot) -> Option<R>,
) -> Option<R> {
    let UnixSocketAddr::Abstract(name) = addr else {
        return None;
    };

    let slot = AbstractSlot::find(name)?;
    let bind = take(slot.slot());
    drop(slot);
    bind
}

pub(crate) fn release_abstract_stream(addr: &UnixSocketAddr) {
    drop(take_abstract_bind(addr, |slot| slot.stream.lock().take()));
}

pub(crate) fn release_abstract_dgram(addr: &UnixSocketAddr) {
    drop(take_abstract_bind(addr, |slot| slot.dgram.lock().take()));
}

/// A Unix domain socket.
pub struct UnixSocket {
    transport: Transport,
    local_addr: Mutex<UnixSocketAddr>,
    remote_addr: Mutex<UnixSocketAddr>,
}
impl UnixSocket {
    /// Create a new Unix socket with the given transport.
    pub fn new(transport: impl Into<Transport>) -> Self {
        Self {
            transport: transport.into(),
            local_addr: Mutex::new(UnixSocketAddr::Unnamed),
            remote_addr: Mutex::new(UnixSocketAddr::Unnamed),
        }
    }
}
impl Configurable for UnixSocket {
    fn get_option_inner(&self, opt: &mut GetSocketOption) -> AxResult<bool> {
        self.transport.get_option_inner(opt)
    }

    fn set_option_inner(&self, opt: SetSocketOption) -> AxResult<bool> {
        self.transport.set_option_inner(opt)
    }
}
impl SocketOps for UnixSocket {
    fn bind(&self, local_addr: SocketAddrEx) -> AxResult {
        let local_addr = local_addr.into_unix()?;
        let mut guard = self.local_addr.lock();
        if matches!(&*guard, UnixSocketAddr::Unnamed) {
            with_slot_or_insert(&local_addr, |slot| self.transport.bind(slot, &local_addr))?;
            *guard = local_addr;
        } else {
            return Err(AxError::InvalidInput);
        }
        Ok(())
    }

    fn connect(&self, remote_addr: SocketAddrEx) -> AxResult {
        let remote_addr = remote_addr.into_unix()?;
        let local_addr = self.local_addr.lock().clone();
        let mut guard = self.remote_addr.lock();
        if matches!(&*guard, UnixSocketAddr::Unnamed) {
            with_slot(&remote_addr, |slot| {
                self.transport.connect(slot, &local_addr)
            })?;
            *guard = remote_addr;
        } else {
            return Err(AxError::InvalidInput);
        }
        Ok(())
    }

    fn listen(&self) -> AxResult {
        Ok(())
    }

    fn accept(&self) -> AxResult<Socket> {
        let (transport, peer_addr) = block_on(interruptible(self.transport.accept()))??;
        Ok(Socket::Unix(Self {
            transport,
            local_addr: Mutex::new(self.local_addr.lock().clone()),
            remote_addr: Mutex::new(peer_addr),
        }))
    }

    fn send(&self, src: impl Read + IoBuf, options: SendOptions) -> AxResult<usize> {
        self.transport.send(src, options)
    }

    fn recv(&self, dst: impl Write, options: RecvOptions<'_>) -> AxResult<usize> {
        self.transport.recv(dst, options)
    }

    fn local_addr(&self) -> AxResult<SocketAddrEx> {
        Ok(SocketAddrEx::Unix(self.local_addr.lock().clone()))
    }

    fn peer_addr(&self) -> AxResult<SocketAddrEx> {
        Ok(SocketAddrEx::Unix(self.remote_addr.lock().clone()))
    }

    fn shutdown(&self, how: Shutdown) -> AxResult {
        self.transport.shutdown(how)
    }
}

impl Pollable for UnixSocket {
    fn poll(&self) -> IoEvents {
        self.transport.poll()
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        self.transport.register(context, events);
    }

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents) {
        self.transport.unregister(waker, events);
    }
}
