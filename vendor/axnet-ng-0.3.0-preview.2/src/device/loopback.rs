// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use core::task::Waker;

use axpoll::PollSet;
use smoltcp::{time::Instant, wire::IpAddress};

use crate::device::Device;

/// Local loopback device. Unicast loopback traffic is delivered directly by
/// the router without device buffers; this device keeps the waker registered
/// by waiters that still observe loopback progress.
pub struct LoopbackDevice {
    poll: PollSet,
}

impl LoopbackDevice {
    pub fn new() -> Self {
        Self {
            poll: PollSet::new(),
        }
    }
}

impl Device for LoopbackDevice {
    fn name(&self) -> &str {
        "lo"
    }

    fn is_loopback(&self) -> bool {
        true
    }

    fn send(&mut self, next_hop: IpAddress, _packet: &[u8], _timestamp: Instant) -> bool {
        warn!("unexpected send through loopback device to {}", next_hop);
        false
    }

    fn register_waker(&self, waker: &Waker) {
        self.poll.register(waker);
    }

    fn unregister_waker(&self, waker: &Waker) {
        self.poll.unregister(waker);
    }

    fn wake(&self) {
        self.poll.wake();
    }
}
