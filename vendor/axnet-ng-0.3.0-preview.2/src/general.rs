// Modified by Team 又是内核 (2026) from axnet-ng 0.3.0-preview.2 (crates.io).
use core::{
    future::poll_fn,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    task::{Poll, Waker},
    time::Duration,
};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, PollGuard, Pollable};
use axtask::future::{block_on, interruptible, timeout};

use crate::{
    consts::MAX_SOCK_BUF as MAX_SOCK_BUFFER,
    get_service,
    options::{Configurable, GetSocketOption, SetSocketOption},
};

/// General options for all sockets.
pub(crate) struct GeneralOptions {
    /// Whether the socket is non-blocking.
    nonblock: AtomicBool,
    /// Whether the socket should reuse the address.
    reuse_address: AtomicBool,
    /// Whether out-of-band data is received inline.
    oob_inline: AtomicBool,
    /// Whether outgoing traffic must use directly connected routes only.
    dont_route: AtomicBool,
    send_buffer_size: AtomicU64,
    receive_buffer_size: AtomicU64,

    send_timeout_nanos: AtomicU64,
    recv_timeout_nanos: AtomicU64,

    device_mask: AtomicU32,
    /// Use the preemptible network poll variant for local transports.
    preemptible_network_poll: AtomicBool,
}
impl Default for GeneralOptions {
    fn default() -> Self {
        Self::new()
    }
}
impl GeneralOptions {
    pub fn new() -> Self {
        Self {
            nonblock: AtomicBool::new(false),
            reuse_address: AtomicBool::new(false),
            oob_inline: AtomicBool::new(false),
            dont_route: AtomicBool::new(false),
            send_buffer_size: AtomicU64::new(64 * 1024),
            receive_buffer_size: AtomicU64::new(64 * 1024),

            send_timeout_nanos: AtomicU64::new(0),
            recv_timeout_nanos: AtomicU64::new(0),

            device_mask: AtomicU32::new(0),
            preemptible_network_poll: AtomicBool::new(false),
        }
    }

    /// Options for transports that do not use IP network interfaces
    /// (Unix-domain sockets): their readiness changes through socket
    /// operations, and their wait loops can poll shared network state with
    /// preemption enabled so timer wakeups are not delayed by the whole poll.
    pub fn local_only() -> Self {
        let options = Self::new();
        options
            .preemptible_network_poll
            .store(true, Ordering::Relaxed);
        options
    }

    fn poll_network(&self) {
        if self.preemptible_network_poll.load(Ordering::Relaxed) {
            crate::poll_interfaces_preemptible();
        } else {
            crate::poll_interfaces();
        }
    }

    pub fn nonblocking(&self) -> bool {
        self.nonblock.load(Ordering::Relaxed)
    }

    pub fn reuse_address(&self) -> bool {
        self.reuse_address.load(Ordering::Relaxed)
    }

    pub fn dont_route(&self) -> bool {
        self.dont_route.load(Ordering::Relaxed)
    }

    pub fn send_timeout(&self) -> Option<Duration> {
        let nanos = self.send_timeout_nanos.load(Ordering::Relaxed);
        (nanos > 0).then(|| Duration::from_nanos(nanos))
    }

    pub fn recv_timeout(&self) -> Option<Duration> {
        let nanos = self.recv_timeout_nanos.load(Ordering::Relaxed);
        (nanos > 0).then(|| Duration::from_nanos(nanos))
    }

    pub fn set_device_mask(&self, mask: u32) {
        self.device_mask.store(mask, Ordering::Release);
    }

    pub fn device_mask(&self) -> u32 {
        self.device_mask.load(Ordering::Acquire)
    }

    pub fn register_waker(&self, waker: &Waker) {
        get_service().register_waker(self.device_mask(), waker);
    }

    /// Register a waker for transport I/O.
    ///
    /// Socket-local wakers handle local/loopback events, so the shared
    /// loopback device poll set is skipped to avoid waking unrelated tasks.
    pub fn register_io_waker(&self, waker: &Waker) {
        get_service().register_io_waker(self.device_mask(), waker);
    }

    /// Register only device wakeups (no protocol timer scan) for sockets
    /// without stack-level timers, such as UDP.
    pub fn register_device_waker(&self, waker: &Waker) {
        get_service().register_device_waker(self.device_mask(), waker);
    }

    pub fn unregister_waker(&self, waker: &Waker) {
        get_service().unregister_waker(self.device_mask(), waker);
    }

    pub fn unregister_io_waker(&self, waker: &Waker) {
        get_service().unregister_io_waker(self.device_mask(), waker);
    }

    pub fn unregister_device_waker(&self, waker: &Waker) {
        get_service().unregister_device_waker(self.device_mask(), waker);
    }

    fn wait_io<P: Pollable, F: FnMut() -> AxResult<T>, T>(
        &self,
        pollable: &P,
        events: IoEvents,
        timeout_duration: Option<Duration>,
        force_nonblocking: bool,
        mut f: F,
    ) -> AxResult<T> {
        match f() {
            Ok(value) => return Ok(value),
            Err(AxError::WouldBlock) => {}
            Err(error) => return Err(error),
        }
        self.poll_network();
        match f() {
            Ok(value) => return Ok(value),
            Err(AxError::WouldBlock) => {}
            Err(error) => return Err(error),
        }
        if self.nonblocking() || force_nonblocking {
            return Err(AxError::WouldBlock);
        }
        let mut registration = PollGuard::new(pollable, events);
        let wait = async {
            let result = interruptible(poll_fn(|cx| {
                if axtask::future::take_deferred_wake() {
                    self.poll_network();
                }
                match f() {
                    Ok(value) => Poll::Ready(Ok(value)),
                    Err(AxError::WouldBlock) => {
                        registration.arm(cx.waker());
                        pollable.register(cx, events);
                        let mut attempts = 0usize;
                        while attempts < 4 && axtask::future::take_deferred_wake() {
                            self.poll_network();
                            match f() {
                                Ok(value) => return Poll::Ready(Ok(value)),
                                Err(AxError::WouldBlock) => {}
                                Err(error) => return Poll::Ready(Err(error)),
                            }
                            registration.arm(cx.waker());
                            pollable.register(cx, events);
                            attempts += 1;
                        }
                        if axtask::future::has_deferred_wake() {
                            // Never sleep with an unconsumed deferred advance.
                            // Leave the flag set and self-wake so the next poll
                            // runs poll_interfaces before trying to block.
                            cx.waker().wake_by_ref();
                        }
                        match f() {
                            Ok(value) => Poll::Ready(Ok(value)),
                            Err(AxError::WouldBlock) => Poll::Pending,
                            Err(error) => Poll::Ready(Err(error)),
                        }
                    }
                    Err(error) => Poll::Ready(Err(error)),
                }
            }))
            .await;
            result.map_err(AxError::from)?
        };
        block_on(timeout(timeout_duration, wait))?
    }

    pub fn send_poller<P: Pollable, F: FnMut() -> AxResult<T>, T>(
        &self,
        pollable: &P,
        f: F,
    ) -> AxResult<T> {
        self.send_poller_with(pollable, false, f)
    }

    pub fn send_poller_with<P: Pollable, F: FnMut() -> AxResult<T>, T>(
        &self,
        pollable: &P,
        force_nonblocking: bool,
        f: F,
    ) -> AxResult<T> {
        let timeout = self.send_timeout();
        let result = self.wait_io(pollable, IoEvents::OUT, timeout, force_nonblocking, f)?;
        // Flush newly queued transmit data while the caller is still active.
        self.poll_network();
        Ok(result)
    }

    /// Like [`send_poller_with`], but allows the caller to perform its own
    /// post-send loopback work (for example direct UDP loopback delivery).
    pub fn send_poller_without_post_poll<P: Pollable, F: FnMut() -> AxResult<T>, T>(
        &self,
        pollable: &P,
        force_nonblocking: bool,
        f: F,
    ) -> AxResult<T> {
        let timeout = self.send_timeout();
        self.wait_io(pollable, IoEvents::OUT, timeout, force_nonblocking, f)
    }

    pub fn recv_poller<P: Pollable, F: FnMut() -> AxResult<T>, T>(
        &self,
        pollable: &P,
        f: F,
    ) -> AxResult<T> {
        self.recv_poller_with(pollable, false, f)
    }

    pub fn recv_poller_with<P: Pollable, F: FnMut() -> AxResult<T>, T>(
        &self,
        pollable: &P,
        force_nonblocking: bool,
        f: F,
    ) -> AxResult<T> {
        let timeout = self.recv_timeout();
        self.wait_io(pollable, IoEvents::IN, timeout, force_nonblocking, f)
    }
}
impl Configurable for GeneralOptions {
    fn get_option_inner(&self, option: &mut GetSocketOption) -> AxResult<bool> {
        use GetSocketOption as O;
        match option {
            O::Error(error) => {
                // TODO(mivik): actual logic
                **error = 0;
            }
            O::NonBlocking(nonblock) => {
                **nonblock = self.nonblocking();
            }
            O::ReuseAddress(reuse) => {
                **reuse = self.reuse_address();
            }
            O::OobInline(oob_inline) => {
                **oob_inline = self.oob_inline.load(Ordering::Relaxed);
            }
            O::DontRoute(dont_route) => {
                **dont_route = self.dont_route();
            }
            O::SendBuffer(size) | O::SendBufferForce(size) => {
                **size = self.send_buffer_size.load(Ordering::Relaxed) as usize;
            }
            O::ReceiveBuffer(size) | O::ReceiveBufferForce(size) => {
                **size = self.receive_buffer_size.load(Ordering::Relaxed) as usize;
            }
            O::SendTimeout(timeout) => {
                **timeout = Duration::from_nanos(self.send_timeout_nanos.load(Ordering::Relaxed));
            }
            O::ReceiveTimeout(timeout) => {
                **timeout = Duration::from_nanos(self.recv_timeout_nanos.load(Ordering::Relaxed));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn set_option_inner(&self, option: SetSocketOption) -> AxResult<bool> {
        use SetSocketOption as O;

        match option {
            O::NonBlocking(nonblock) => {
                self.nonblock.store(*nonblock, Ordering::Relaxed);
            }
            O::ReuseAddress(reuse) => {
                self.reuse_address.store(*reuse, Ordering::Relaxed);
            }
            O::OobInline(oob_inline) => {
                self.oob_inline.store(*oob_inline, Ordering::Relaxed);
            }
            O::DontRoute(dont_route) => {
                self.dont_route.store(*dont_route, Ordering::Relaxed);
            }
            O::SendBuffer(size) | O::SendBufferForce(size) => {
                self.send_buffer_size
                    .store((*size).min(MAX_SOCK_BUFFER) as u64, Ordering::Relaxed);
            }
            O::ReceiveBuffer(size) | O::ReceiveBufferForce(size) => {
                self.receive_buffer_size
                    .store((*size).min(MAX_SOCK_BUFFER) as u64, Ordering::Relaxed);
            }
            O::SendTimeout(timeout) => {
                self.send_timeout_nanos
                    .store(timeout.as_nanos() as u64, Ordering::Relaxed);
            }
            O::ReceiveTimeout(timeout) => {
                self.recv_timeout_nanos
                    .store(timeout.as_nanos() as u64, Ordering::Relaxed);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
