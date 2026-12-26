// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
mod epoll;
mod poll;
mod select;

use core::task::{Context, Waker};

use axtask::current;

pub use self::{epoll::*, poll::*, select::*};
use crate::task::has_deliverable_signal;

/// Checks for a pending task interrupt or a deliverable signal under the
/// current mask. Callers poll descriptors first and only call this when the
/// call would otherwise block, so ready events win over pending signals.
#[inline]
fn interrupted_now() -> bool {
    let noop_cx = Context::from_waker(Waker::noop());
    current().poll_interrupt(&noop_cx).is_ready() || has_deliverable_signal()
}
