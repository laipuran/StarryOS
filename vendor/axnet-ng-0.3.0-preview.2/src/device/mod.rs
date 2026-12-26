// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use alloc::vec::Vec;
use core::task::Waker;

use smoltcp::{time::Instant, wire::IpAddress};

mod ethernet;
mod loopback;
#[cfg(feature = "vsock")]
mod vsock;

pub use ethernet::*;
pub use loopback::*;
#[cfg(feature = "vsock")]
pub use vsock::*;

/// One IP datagram queued between the device and the network interface.
///
/// `data` may keep a larger allocation for reuse; only the first `len` bytes
/// belong to the current packet.
pub(crate) struct Frame {
    pub data: Vec<u8>,
    pub len: usize,
}

impl Frame {
    pub fn new(data: Vec<u8>) -> Self {
        let len = data.len();
        Self { data, len }
    }
}

pub trait Device: Send + Sync {
    fn name(&self) -> &str;

    /// Whether this device is the local loopback interface.
    fn is_loopback(&self) -> bool {
        false
    }

    /// Receive one IP packet from the device, if available.
    fn recv_packet(&mut self, timestamp: Instant) -> Option<Frame> {
        let _ = timestamp;
        None
    }

    /// Sends a packet to the next hop.
    ///
    /// Returns `true` if this operation resulted in the readiness of receive
    /// operation and the stack should poll again for local delivery.
    fn send(&mut self, next_hop: IpAddress, packet: &[u8], timestamp: Instant) -> bool;

    fn register_waker(&self, waker: &Waker);

    /// Remove a previously registered device waker.
    fn unregister_waker(&self, _waker: &Waker) {}

    /// Wake tasks waiting for local ingress on this device.
    fn wake(&self) {}
}
