// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{boxed::Box, sync::Arc, vec::Vec};

use axerrno::{AxError, AxResult};
use axnet::{CMsgData, raw::Control};
use linux_raw_sys::net::*;

use crate::{
    file::{FileLike, get_file_like},
    mm::UserPtr,
};

pub enum CMsg {
    Rights { fds: Vec<Arc<dyn FileLike>> },
}
impl CMsg {
    pub fn parse(hdr: cmsghdr, data: &[u8]) -> AxResult<CMsgData> {
        Ok(match (hdr.cmsg_level as u32, hdr.cmsg_type as u32) {
            (SOL_IPV6, kind @ (IPV6_HOPLIMIT | IPV6_TCLASS)) => {
                let value = i32::from_ne_bytes(data.try_into().map_err(|_| AxError::InvalidInput)?);
                Box::new(if kind == IPV6_HOPLIMIT {
                    Control::HopLimit(value)
                } else {
                    Control::TrafficClass(value)
                }) as CMsgData
            }
            (SOL_SOCKET, SCM_RIGHTS) => {
                if data.len() % size_of::<i32>() != 0 {
                    return Err(AxError::InvalidInput);
                }
                let mut fds = Vec::new();
                for fd in data.chunks_exact(size_of::<i32>()) {
                    let fd = i32::from_ne_bytes(fd.try_into().unwrap());
                    if fd < 0 {
                        return Err(AxError::BadFileDescriptor);
                    }
                    let f = get_file_like(fd)?;
                    fds.push(f);
                }
                Box::new(Self::Rights { fds }) as CMsgData
            }
            _ => {
                return Err(AxError::InvalidInput);
            }
        })
    }
}

pub struct CMsgBuilder<'a> {
    hdr: UserPtr<cmsghdr>,
    len: &'a mut usize,
    capacity: usize,
    flags: &'a mut u32,
}
impl<'a> CMsgBuilder<'a> {
    pub fn new(msg: UserPtr<cmsghdr>, len: &'a mut usize, flags: &'a mut u32) -> Self {
        let capacity = if msg.is_null() { 0 } else { *len };
        *len = 0;
        Self {
            hdr: msg,
            len,
            capacity,
            flags,
        }
    }

    pub fn push_ipv6(&mut self, control: &Control) -> AxResult<bool> {
        use axnet::raw::RecvControl::*;
        let Control::Received(kind, bytes) = control else {
            return Err(AxError::InvalidInput);
        };
        let ty = match kind {
            PacketInfo => IPV6_PKTINFO,
            HopLimit => IPV6_HOPLIMIT,
            TrafficClass => IPV6_TCLASS,
            Routing => IPV6_RTHDR,
            HopOptions => IPV6_HOPOPTS,
            DestOptions => IPV6_DSTOPTS,
            OldPacketInfo => IPV6_2292PKTINFO,
            OldHopLimit => IPV6_2292HOPLIMIT,
            OldRouting => IPV6_2292RTHDR,
            OldHopOptions => IPV6_2292HOPOPTS,
            OldDestOptions => IPV6_2292DSTOPTS,
        };
        let mut truncated = false;
        let pushed = self.push(SOL_IPV6, ty, |dst| {
            let n = dst.len().min(bytes.len());
            truncated = n < bytes.len();
            dst[..n].copy_from_slice(&bytes[..n]);
            Ok(n)
        })?;
        if truncated {
            *self.flags |= MSG_CTRUNC;
        }
        Ok(pushed)
    }

    pub fn push(
        &mut self,
        level: u32,
        ty: u32,
        body: impl FnOnce(&mut [u8]) -> AxResult<usize>,
    ) -> AxResult<bool> {
        let Some(body_capacity) = (self.capacity - *self.len).checked_sub(size_of::<cmsghdr>())
        else {
            *self.flags |= MSG_CTRUNC;
            return Ok(false);
        };

        let hdr = self.hdr.get_as_mut()?;
        hdr.cmsg_level = level as _;
        hdr.cmsg_type = ty as _;

        let data = UserPtr::<u8>::from(self.hdr.address().as_usize() + size_of::<cmsghdr>())
            .get_as_mut_slice(body_capacity)?;
        let body_len = body(data)?;

        let cmsg_len = size_of::<cmsghdr>() + body_len;
        hdr.cmsg_len = cmsg_len;
        let space = cmsg_len
            .next_multiple_of(size_of::<usize>())
            .min(self.capacity - *self.len);
        self.hdr = UserPtr::from(hdr as *const _ as usize + space);
        *self.len += space;
        Ok(true)
    }
}
