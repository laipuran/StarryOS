use alloc::vec::Vec;
use core::mem::{self, MaybeUninit};

use axerrno::{AxError, AxResult};
use axio::prelude::*;
use bytemuck::AnyBitPattern;
use memory_addr::PAGE_SIZE_4K;
use starry_vm::VmPtr;

use crate::mm::{copy_from_user, copy_to_user};

#[repr(C)]
#[derive(Debug, Copy, Clone, AnyBitPattern)]
pub struct IoVec {
    pub iov_base: *mut u8,
    pub iov_len: isize,
}

#[derive(Default)]
pub struct IoVectorBuf {
    iovs: *const IoVec,
    iovcnt: usize,
    len: usize,
}

impl IoVectorBuf {
    pub fn new(iovs: *const IoVec, iovcnt: usize) -> AxResult<Self> {
        if iovcnt > 1024 {
            return Err(AxError::InvalidInput);
        }
        let mut len = 0;
        for i in 0..iovcnt {
            let iov = iovs.wrapping_add(i).vm_read()?;
            if iov.iov_len < 0 {
                return Err(AxError::InvalidInput);
            }
            len += iov.iov_len as usize;
        }
        Ok(Self { iovs, iovcnt, len })
    }

    pub fn into_io(self) -> IoVectorBufIo {
        IoVectorBufIo {
            inner: self,
            start: 0,
            offset: 0,
        }
    }
}

/// A validated snapshot of pwritev descriptors and their total length.
pub(crate) struct PwritevIoVectorBuf {
    iovs: Vec<IoVec>,
    len: usize,
}

impl PwritevIoVectorBuf {
    pub(crate) fn new(iovs: *const IoVec, iovcnt: usize) -> AxResult<Self> {
        if iovcnt > 1024 {
            return Err(AxError::InvalidInput);
        }
        let mut iovs_snapshot = Vec::new();
        iovs_snapshot
            .try_reserve_exact(iovcnt)
            .map_err(|_| AxError::NoMemory)?;
        let mut len = 0usize;
        for i in 0..iovcnt {
            let iov = iovs.wrapping_add(i).vm_read()?;
            if iov.iov_len < 0 {
                return Err(AxError::InvalidInput);
            }
            len = len
                .checked_add(iov.iov_len as usize)
                .filter(|len| *len <= isize::MAX as usize)
                .ok_or(AxError::InvalidInput)?;
            iovs_snapshot.push(iov);
        }
        Ok(Self {
            iovs: iovs_snapshot,
            len,
        })
    }

    pub(crate) fn into_io(self) -> PwritevIoVectorBufIo {
        PwritevIoVectorBufIo {
            inner: self,
            start: 0,
            offset: 0,
        }
    }
}

pub struct IoVectorBufIo {
    inner: IoVectorBuf,
    start: usize,
    offset: usize,
}

impl IoVectorBufIo {
    fn skip_empty(&mut self) -> AxResult<()> {
        while self.start < self.inner.iovcnt {
            let iov = self.inner.iovs.wrapping_add(self.start).vm_read()?;
            if iov.iov_len as usize > self.offset {
                break;
            }
            self.offset = 0;
            self.start += 1;
        }
        Ok(())
    }
}

impl Read for IoVectorBufIo {
    #[inline(always)]
    fn read(&mut self, buf: &mut [u8]) -> AxResult<usize> {
        let mut count = 0;
        loop {
            self.skip_empty()?;
            if self.start >= self.inner.iovcnt {
                break;
            }
            let iov = self.inner.iovs.wrapping_add(self.start).vm_read()?;
            let len = (iov.iov_len as usize - self.offset).min(buf.len() - count);
            if len == 0 {
                break;
            }
            copy_from_user(iov.iov_base.wrapping_add(self.offset), unsafe {
                mem::transmute::<&mut [u8], &mut [MaybeUninit<u8>]>(&mut buf[count..count + len])
            })?;
            self.offset += len;
            self.inner.len -= len;
            count += len;
        }
        Ok(count)
    }
}

impl Write for IoVectorBufIo {
    #[inline(always)]
    fn write(&mut self, buf: &[u8]) -> AxResult<usize> {
        let mut count = 0;
        loop {
            self.skip_empty()?;
            if self.start >= self.inner.iovcnt {
                break;
            }
            let iov = self.inner.iovs.wrapping_add(self.start).vm_read()?;
            let len = (iov.iov_len as usize - self.offset).min(buf.len() - count);
            if len == 0 {
                break;
            }
            copy_to_user(
                iov.iov_base.wrapping_add(self.offset),
                &buf[count..count + len],
            )?;
            self.offset += len;
            self.inner.len -= len;
            count += len;
        }
        Ok(count)
    }

    fn flush(&mut self) -> AxResult {
        Ok(())
    }
}

impl IoBuf for IoVectorBufIo {
    fn remaining(&self) -> usize {
        self.inner.len
    }
}

impl IoBufMut for IoVectorBufIo {
    fn remaining_mut(&self) -> usize {
        self.inner.len
    }
}

/// A pwritev-only source with stable iovec bounds that preserves copied prefixes on faults.
pub(crate) struct PwritevIoVectorBufIo {
    inner: PwritevIoVectorBuf,
    start: usize,
    offset: usize,
}

impl PwritevIoVectorBufIo {
    fn next_iovec(&mut self) -> AxResult<Option<IoVec>> {
        while self.start < self.inner.iovs.len() {
            let iov = self.inner.iovs[self.start];
            let iov_len = usize::try_from(iov.iov_len).map_err(|_| AxError::InvalidInput)?;
            if iov_len > self.offset {
                return Ok(Some(iov));
            }
            self.offset = 0;
            self.start += 1;
        }
        Ok(None)
    }
}

impl Read for PwritevIoVectorBufIo {
    #[inline(always)]
    fn read(&mut self, buf: &mut [u8]) -> AxResult<usize> {
        let mut count = 0;
        while count < buf.len() && self.inner.len > 0 {
            let iov = match self.next_iovec() {
                Ok(Some(iov)) => iov,
                Ok(None) => break,
                Err(error) => return if count > 0 { Ok(count) } else { Err(error) },
            };
            let Some(iov_remaining) = usize::try_from(iov.iov_len)
                .ok()
                .and_then(|iov_len| iov_len.checked_sub(self.offset))
            else {
                let error = AxError::InvalidInput;
                return if count > 0 { Ok(count) } else { Err(error) };
            };
            let ptr = iov.iov_base.wrapping_add(self.offset);
            let page_remaining = PAGE_SIZE_4K - (ptr as usize % PAGE_SIZE_4K);
            let len = iov_remaining
                .min(buf.len() - count)
                .min(self.inner.len)
                .min(page_remaining);
            if len == 0 {
                break;
            }

            if let Err(error) = copy_from_user(ptr, unsafe {
                mem::transmute::<&mut [u8], &mut [MaybeUninit<u8>]>(&mut buf[count..count + len])
            }) {
                let error = error.into();
                return if count > 0 { Ok(count) } else { Err(error) };
            }

            self.offset += len;
            self.inner.len -= len;
            count += len;
        }
        Ok(count)
    }
}

impl IoBuf for PwritevIoVectorBufIo {
    fn remaining(&self) -> usize {
        self.inner.len
    }
}
