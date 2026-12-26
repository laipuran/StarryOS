// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{borrow::Cow, format, sync::Arc};
use core::{ffi::c_int, ops::Deref, task::Context};

use axerrno::{AxError, AxResult};
use axnet::{
    RecvOptions, SendFlags, SendOptions, Socket as SocketInner, SocketOps, ZcSeg,
    options::{Configurable, GetSocketOption, SetSocketOption},
};
use axpoll::{IoEvents, Pollable};
use linux_raw_sys::general::S_IFSOCK;

use super::{FileLike, Kstat};
use crate::file::{IoDst, IoSrc, get_file_like};

pub struct Socket(pub SocketInner);

impl Deref for Socket {
    type Target = SocketInner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Socket {
    const ZC_MAX_BYTES: usize = 64 * 4096;

    /// Page-pinned loopback write fast path. `None` means the ordinary
    /// VmBytes path should run (non-loopback, unaligned, or not ready).
    pub(crate) fn try_write_user_zc(&self, buf: *const u8, len: usize) -> Option<AxResult<usize>> {
        if len == 0 || len > Self::ZC_MAX_BYTES || len % 4096 != 0 || (buf as usize) % 4096 != 0 {
            return None;
        }
        enum Kind<'a> {
            Tcp(&'a axnet::tcp::TcpSocket),
            Udp(&'a axnet::udp::UdpSocket),
        }
        let kind = match &self.0 {
            SocketInner::Tcp(tcp) if tcp.zc_send_supported() => Kind::Tcp(tcp),
            SocketInner::Udp(udp) if udp.zc_send_supported() => Kind::Udp(udp),
            _ => return None,
        };
        let mut segs = [ZcSeg::default(); 64];
        let pages = crate::mm::zc::pin_user_pages(buf as usize, len, &mut segs)?;
        let r = match kind {
            Kind::Tcp(tcp) => tcp.send_zc(&segs[..pages], SendFlags::empty()),
            Kind::Udp(udp) => udp.send_zc(&segs[..pages], SendFlags::empty()),
        };
        match r {
            Ok(true) => Some(Ok(len)),
            Ok(false) => {
                crate::mm::zc::release_pages(&segs[..pages]);
                None
            }
            Err(err) => {
                crate::mm::zc::release_pages(&segs[..pages]);
                Some(Err(err))
            }
        }
    }

    /// Page-pinned loopback read fast path. `None` falls back to the ordinary
    /// VmBytes copy path (including when the ring holds inline bytes).
    pub(crate) fn try_read_user_zc(&self, buf: *mut u8, len: usize) -> Option<AxResult<usize>> {
        if !(4096..=Self::ZC_MAX_BYTES).contains(&len)
            || len % 4096 != 0
            || (buf as usize) % 4096 != 0
        {
            return None;
        }
        enum Kind<'a> {
            Tcp(&'a axnet::tcp::TcpSocket),
            Udp(&'a axnet::udp::UdpSocket),
        }
        let kind = match &self.0 {
            SocketInner::Tcp(tcp) if tcp.zc_recv_supported() => Kind::Tcp(tcp),
            SocketInner::Udp(udp) if udp.zc_recv_supported() => Kind::Udp(udp),
            _ => return None,
        };
        let wr = match kind {
            Kind::Tcp(tcp) => tcp.wait_zc_ready(),
            Kind::Udp(udp) => udp.wait_zc_ready(),
        };
        match wr {
            Ok(true) => {}
            Ok(false) => return None,
            Err(err) => return Some(Err(err)),
        }
        crate::mm::zc::recv_zc_pages(buf as usize, len, |out| match kind {
            Kind::Tcp(tcp) => tcp.try_pop_zc_ready(out),
            Kind::Udp(udp) => udp.try_pop_zc_ready(out),
        })
        .map(Ok)
    }
}

impl FileLike for Socket {
    fn read(&self, dst: &mut IoDst) -> AxResult<usize> {
        self.recv(dst, RecvOptions::default())
    }

    fn write(&self, src: &mut IoSrc) -> AxResult<usize> {
        self.send(src, SendOptions::default())
    }

    fn stat(&self) -> AxResult<Kstat> {
        // TODO(mivik): implement stat for sockets
        Ok(Kstat {
            mode: S_IFSOCK | 0o777u32, // rwxrwxrwx
            blksize: 4096,
            ..Default::default()
        })
    }

    fn nonblocking(&self) -> bool {
        let mut result = false;
        self.get_option(GetSocketOption::NonBlocking(&mut result))
            .unwrap();
        result
    }

    fn set_nonblocking(&self, nonblocking: bool) -> AxResult<()> {
        self.0
            .set_option(SetSocketOption::NonBlocking(&nonblocking))
    }

    fn path(&self) -> Cow<'_, str> {
        format!("socket:[{}]", self as *const _ as usize).into()
    }

    fn from_fd(fd: c_int) -> AxResult<Arc<Self>>
    where
        Self: Sized + 'static,
    {
        let file = get_file_like(fd)?;
        if file.is_path_only() {
            return Err(AxError::BadFileDescriptor);
        }
        file.downcast_arc().map_err(|_| AxError::NotASocket)
    }
}
impl Pollable for Socket {
    fn poll(&self) -> IoEvents {
        self.0.poll()
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        self.0.register(context, events);
    }

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents) {
        self.0.unregister(waker, events);
    }
}
