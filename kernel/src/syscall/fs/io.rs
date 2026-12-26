// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{borrow::Cow, sync::Arc, vec};
use core::{
    ffi::{c_char, c_int},
    sync::atomic::{AtomicBool, Ordering},
    task::Context,
};

use axerrno::{AxError, AxResult, LinuxError};
use axfs::{FS_CONTEXT, FileBackend, FileFlags, OpenOptions};
use axfs_ng_vfs::NodeType;
use axio::SeekFrom;
use axpoll::{IoEvents, Pollable};
use axtask::current;
use linux_raw_sys::general::{
    __kernel_off_t, FALLOC_FL_KEEP_SIZE, FALLOC_FL_PUNCH_HOLE, IN_CLOEXEC, IN_NONBLOCK, O_ACCMODE,
    O_APPEND, O_CLOEXEC, O_DSYNC, O_LARGEFILE, O_NOATIME, O_NONBLOCK, O_SYNC,
};
use starry_vm::{VmMutPtr, VmPtr};
use syscalls::Sysno;

use crate::{
    file::{Directory, FdObjectRef, File, FileLike, Pipe, get_file_like, with_fd_object},
    mm::{IoVec, IoVectorBuf, PwritevIoVectorBuf, UserConstPtr, VmBytes, VmBytesMut},
    task::Thread,
};

struct DummyFd {
    path_only: bool,
    non_blocking: AtomicBool,
}
impl FileLike for DummyFd {
    fn path(&self) -> Cow<'_, str> {
        "anon_inode:[dummy]".into()
    }

    fn is_path_only(&self) -> bool {
        self.path_only
    }

    fn nonblocking(&self) -> bool {
        self.non_blocking.load(Ordering::Acquire)
    }

    fn set_nonblocking(&self, non_blocking: bool) -> AxResult {
        self.non_blocking.store(non_blocking, Ordering::Release);
        Ok(())
    }
}
impl Pollable for DummyFd {
    fn poll(&self) -> IoEvents {
        IoEvents::empty()
    }

    fn register(&self, _context: &mut Context<'_>, _events: IoEvents) {}
}

#[inline(always)]
fn with_positional_file<R>(
    thr: &Thread,
    fd: c_int,
    f: impl FnOnce(&File) -> AxResult<R>,
) -> AxResult<R> {
    with_fd_object(thr, fd, |obj| match obj {
        FdObjectRef::File(file) => f(file),
        FdObjectRef::Other(any) => Err(if any.is::<Directory>() {
            AxError::IsADirectory
        } else {
            AxError::from(LinuxError::ESPIPE)
        }),
    })
}

pub(crate) fn should_fallback_to_qemu() -> bool {
    current().name().starts_with("qemu-")
}

pub(super) fn add_dummy_fd(sysno: Sysno, cloexec: bool, non_blocking: bool) -> AxResult<isize> {
    if should_fallback_to_qemu() {
        // We need to be honest to qemu, since it can automatically fallback to
        // other strategies.
        return Err(AxError::Unsupported);
    }
    warn!("Dummy fd created: {sysno}");
    DummyFd {
        path_only: sysno == Sysno::open_tree,
        non_blocking: AtomicBool::new(non_blocking),
    }
    .add_to_fd_table(cloexec)
    .map(|fd| fd as isize)
}

pub fn sys_dummy_fd(sysno: Sysno) -> AxResult<isize> {
    add_dummy_fd(sysno, false, false)
}

pub fn sys_inotify_init1(flags: u32) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_inotify_init1 <= flags: {flags:#x}");
    if flags & !(IN_CLOEXEC | IN_NONBLOCK) != 0 {
        return Err(AxError::InvalidInput);
    }
    add_dummy_fd(
        Sysno::inotify_init1,
        flags & IN_CLOEXEC != 0,
        flags & IN_NONBLOCK != 0,
    )
}

pub fn sys_fanotify_init(flags: u32, event_f_flags: u32) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_fanotify_init <= flags: {flags:#x}, event_f_flags: {event_f_flags:#x}");

    const FAN_CLOEXEC: u32 = 0x0000_0001;
    const FAN_NONBLOCK: u32 = 0x0000_0002;
    const FAN_CLASS_CONTENT: u32 = 0x0000_0004;
    const FAN_CLASS_PRE_CONTENT: u32 = 0x0000_0008;
    const FAN_UNLIMITED_QUEUE: u32 = 0x0000_0010;
    const FAN_UNLIMITED_MARKS: u32 = 0x0000_0020;
    const FAN_ENABLE_AUDIT: u32 = 0x0000_0040;
    const FAN_REPORT_PIDFD: u32 = 0x0000_0080;
    const FAN_REPORT_TID: u32 = 0x0000_0100;
    const FAN_REPORT_FID: u32 = 0x0000_0200;
    const FAN_REPORT_DIR_FID: u32 = 0x0000_0400;
    const FAN_REPORT_NAME: u32 = 0x0000_0800;
    const FAN_REPORT_TARGET_FID: u32 = 0x0000_1000;
    const FAN_REPORT_FD_ERROR: u32 = 0x0000_2000;
    const FAN_REPORT_MNT: u32 = 0x0000_4000;

    const FAN_ALL_INIT_FLAGS: u32 = FAN_CLOEXEC
        | FAN_NONBLOCK
        | FAN_CLASS_CONTENT
        | FAN_CLASS_PRE_CONTENT
        | FAN_UNLIMITED_QUEUE
        | FAN_UNLIMITED_MARKS
        | FAN_ENABLE_AUDIT
        | FAN_REPORT_PIDFD
        | FAN_REPORT_TID
        | FAN_REPORT_FID
        | FAN_REPORT_DIR_FID
        | FAN_REPORT_NAME
        | FAN_REPORT_TARGET_FID
        | FAN_REPORT_FD_ERROR
        | FAN_REPORT_MNT;
    const FAN_CLASS_BITS: u32 = FAN_CLASS_CONTENT | FAN_CLASS_PRE_CONTENT;
    const FAN_FID_BITS: u32 =
        FAN_REPORT_FID | FAN_REPORT_DIR_FID | FAN_REPORT_NAME | FAN_REPORT_TARGET_FID;
    const FAN_ALL_EVENT_F_BITS: u32 =
        O_ACCMODE | O_APPEND | O_NONBLOCK | O_SYNC | O_DSYNC | O_CLOEXEC | O_LARGEFILE | O_NOATIME;

    if flags & !FAN_ALL_INIT_FLAGS != 0 {
        return Err(AxError::InvalidInput);
    }
    let class = flags & FAN_CLASS_BITS;
    if class == FAN_CLASS_BITS {
        return Err(AxError::InvalidInput);
    }
    let fid_mode = flags & FAN_FID_BITS;
    if fid_mode != 0 && class != 0 {
        return Err(AxError::InvalidInput);
    }
    if flags & FAN_REPORT_NAME != 0 && flags & FAN_REPORT_DIR_FID == 0 {
        return Err(AxError::InvalidInput);
    }
    if flags & FAN_REPORT_TARGET_FID != 0
        && (flags & FAN_REPORT_NAME == 0 || flags & FAN_REPORT_FID == 0)
    {
        return Err(AxError::InvalidInput);
    }
    if flags & FAN_REPORT_MNT != 0 {
        if class != 0 {
            return Err(AxError::InvalidInput);
        }
        if flags & (FAN_FID_BITS | FAN_REPORT_FD_ERROR) != 0 {
            return Err(AxError::InvalidInput);
        }
    }
    if event_f_flags & !FAN_ALL_EVENT_F_BITS != 0 || event_f_flags & O_ACCMODE == O_ACCMODE {
        return Err(AxError::InvalidInput);
    }

    add_dummy_fd(
        Sysno::fanotify_init,
        flags & FAN_CLOEXEC != 0,
        flags & FAN_NONBLOCK != 0,
    )
}

/// Read data from the file indicated by `fd`.
///
/// Return the read size if success.
#[inline(always)]
pub fn sys_read(thr: &Thread, fd: i32, buf: *mut u8, len: usize) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_read <= fd: {fd}, buf: {buf:p}, len: {len}");
    with_fd_object(
        thr,
        fd,
        #[inline(always)]
        |obj| {
            let n = match obj {
                FdObjectRef::File(file) => file.read_vm(VmBytesMut::new(buf, len))?,
                FdObjectRef::Other(file) => {
                    if let Some(socket) = file.downcast_ref::<crate::file::Socket>()
                        && let Some(result) = socket.try_read_user_zc(buf, len)
                    {
                        return result.map(|n| n as _);
                    }
                    file.read(&mut VmBytesMut::new(buf, len))?
                }
            };
            Ok(n as _)
        },
    )
}

#[inline(always)]
pub fn sys_readv(thr: &Thread, fd: i32, iov: *const IoVec, iovcnt: usize) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_readv <= fd: {fd}, iovcnt: {iovcnt}");
    if iovcnt == 1
        && let Ok(one) = crate::mm::load_iovec(iov, 0)
    {
        if one.iov_len < 0 {
            return Err(AxError::InvalidInput);
        }
        if one.iov_len > 0 {
            let dst = VmBytesMut::new(one.iov_base, one.iov_len as usize);
            return with_fd_object(thr, fd, |obj| match obj {
                FdObjectRef::File(file) => file.read_vm(dst).map(|n| n as _),
                FdObjectRef::Other(file) => {
                    if let Some(socket) = file.downcast_ref::<crate::file::Socket>()
                        && let Some(result) = socket.try_read_user_zc(dst.ptr, dst.len)
                    {
                        return result.map(|n| n as _);
                    }
                    file.read(&mut VmBytesMut::new(dst.ptr, dst.len))
                        .map(|n| n as _)
                }
            });
        }
    }
    let mut dst = IoVectorBuf::new(iov, iovcnt)?.into_io();
    with_fd_object(thr, fd, |obj| match obj {
        FdObjectRef::File(file) => file.read_typed(&mut dst).map(|n| n as _),
        FdObjectRef::Other(file) => file.read(&mut dst).map(|n| n as _),
    })
}

/// Write data to the file indicated by `fd`.
///
/// Return the written size if success.
#[inline(always)]
pub fn sys_write(thr: &Thread, fd: i32, buf: *mut u8, len: usize) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_write <= fd: {fd}, buf: {buf:p}, len: {len}");
    with_fd_object(
        thr,
        fd,
        #[inline(always)]
        |obj| {
            let n = match obj {
                FdObjectRef::File(file) => file.write_vm(VmBytes::new(buf, len))?,
                FdObjectRef::Other(file) => {
                    if let Some(socket) = file.downcast_ref::<crate::file::Socket>()
                        && let Some(result) = socket.try_write_user_zc(buf, len)
                    {
                        return result.map(|n| n as _);
                    }
                    file.write(&mut VmBytes::new(buf, len))?
                }
            };
            Ok(n as _)
        },
    )
}

#[inline(always)]
pub fn sys_writev(thr: &Thread, fd: i32, iov: *const IoVec, iovcnt: usize) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_writev <= fd: {fd}, iovcnt: {iovcnt}");
    if iovcnt == 1
        && let Ok(one) = crate::mm::load_iovec(iov, 0)
    {
        if one.iov_len < 0 {
            return Err(AxError::InvalidInput);
        }
        if one.iov_len > 0 {
            let src = VmBytes::new(one.iov_base, one.iov_len as usize);
            return with_fd_object(thr, fd, |obj| match obj {
                FdObjectRef::File(file) => file.write_vm(src).map(|n| n as _),
                FdObjectRef::Other(file) => {
                    if let Some(socket) = file.downcast_ref::<crate::file::Socket>()
                        && let Some(result) = socket.try_write_user_zc(src.ptr, src.len)
                    {
                        return result.map(|n| n as _);
                    }
                    file.write(&mut VmBytes::new(src.ptr, src.len))
                        .map(|n| n as _)
                }
            });
        }
    }
    let mut src = IoVectorBuf::new(iov, iovcnt)?.into_io();
    with_fd_object(thr, fd, |obj| match obj {
        FdObjectRef::File(file) => file.write_typed(&mut src).map(|n| n as _),
        FdObjectRef::Other(file) => file.write(&mut src).map(|n| n as _),
    })
}

#[inline(always)]
pub fn sys_lseek(
    thr: &Thread,
    fd: c_int,
    offset: __kernel_off_t,
    whence: c_int,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_lseek <= {fd} {offset} {whence}");
    let pos = match whence {
        0 => SeekFrom::Start(offset as _),
        1 => SeekFrom::Current(offset as _),
        2 => SeekFrom::End(offset as _),
        _ => return Err(AxError::InvalidInput),
    };
    with_fd_object(thr, fd, |obj| match obj {
        FdObjectRef::File(file) => Ok(file.seek(pos)? as _),
        FdObjectRef::Other(any) => Err(if any.is::<Directory>() {
            AxError::IsADirectory
        } else {
            AxError::BrokenPipe
        }),
    })
}

pub fn sys_truncate(path: UserConstPtr<c_char>, length: __kernel_off_t) -> AxResult<isize> {
    let path = path.get_as_str()?;
    #[cfg(debug_assertions)]
    debug!("sys_truncate <= {path:?} {length}");
    if length < 0 {
        return Err(AxError::InvalidInput);
    }
    let file = OpenOptions::new()
        .write(true)
        .open(&FS_CONTEXT.lock(), path)?
        .into_file()?;
    let _lease = crate::file::lease::Lease::open(file.location(), true, true, false)?;
    file.access(FileFlags::WRITE)?.set_len(length as _)?;
    Ok(0)
}

pub fn sys_ftruncate(fd: c_int, length: __kernel_off_t) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_ftruncate <= {fd} {length}");
    if length < 0 {
        return Err(AxError::InvalidInput);
    }
    let file = get_file_like(fd)?;
    if file.is_path_only() {
        return Err(AxError::BadFileDescriptor);
    }
    let file = file
        .downcast_ref::<File>()
        .ok_or(AxError::InvalidInput)?
        .inner();
    if file.location().node_type() != NodeType::RegularFile
        || !file.flags().contains(FileFlags::WRITE)
    {
        return Err(AxError::InvalidInput);
    }
    if file.location().is_read_only() {
        return Err(AxError::ReadOnlyFilesystem);
    }
    file.access(FileFlags::WRITE)?.set_len(length as _)?;
    Ok(0)
}

pub fn sys_fallocate(
    fd: c_int,
    mode: u32,
    offset: __kernel_off_t,
    len: __kernel_off_t,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_fallocate <= fd: {fd}, mode: {mode}, offset: {offset}, len: {len}");
    let keep_size = mode & FALLOC_FL_KEEP_SIZE != 0;
    let punch = mode == (FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE);
    if offset < 0 || len <= 0 || (mode != 0 && mode != FALLOC_FL_KEEP_SIZE && !punch) {
        return Err(AxError::InvalidInput);
    }
    let end = offset
        .checked_add(len)
        .ok_or(AxError::from(LinuxError::EFBIG))? as u64;
    let f = File::from_fd(fd)?;
    let inner = f.inner();
    let file = inner.access(FileFlags::WRITE)?;
    if let FileBackend::Cached(cache) = file
        && cache.in_memory()
    {
        let range = offset as u64..end;
        if punch {
            cache.punch_hole(range)?;
        } else {
            cache.preallocate(range, keep_size)?;
        }
    } else if punch {
        return Err(AxError::InvalidInput);
    } else if !keep_size {
        file.set_len(file.location().len()?.max(end))?;
    }
    Ok(0)
}

pub fn sys_fsync(fd: c_int) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_fsync <= {fd}");
    let f = File::from_fd(fd)?;
    f.inner().sync(false)?;
    Ok(0)
}

pub fn sys_fdatasync(fd: c_int) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_fdatasync <= {fd}");
    let f = File::from_fd(fd)?;
    f.inner().sync(true)?;
    Ok(0)
}

pub fn sys_fadvise64(
    fd: c_int,
    offset: __kernel_off_t,
    len: __kernel_off_t,
    advice: u32,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_fadvise64 <= fd: {fd}, offset: {offset}, len: {len}, advice: {advice}");
    let _ = (offset, len);
    if Pipe::from_fd(fd).is_ok() {
        return Err(AxError::BrokenPipe);
    }
    if advice > 5 {
        return Err(AxError::InvalidInput);
    }
    Ok(0)
}

#[inline(always)]
pub fn sys_pread64(
    thr: &Thread,
    fd: c_int,
    buf: *mut u8,
    len: usize,
    offset: __kernel_off_t,
) -> AxResult<isize> {
    with_positional_file(thr, fd, |f| {
        if offset < 0 {
            return Err(AxError::InvalidInput);
        }
        let mut copy = |data: &[u8]| -> AxResult<usize> {
            crate::mm::copy_to_user(buf, data)?;
            Ok(data.len())
        };
        if let Some(n) = f.inner().read_at_fast(offset as u64, len, &mut copy)? {
            return Ok(n as _);
        }
        let read = f.inner().read_at(VmBytesMut::new(buf, len), offset as _)?;
        Ok(read as _)
    })
}

#[inline(always)]
pub fn sys_pwrite64(
    thr: &Thread,
    fd: c_int,
    buf: *const u8,
    len: usize,
    offset: __kernel_off_t,
) -> AxResult<isize> {
    if len == 0 {
        return Ok(0);
    }
    with_positional_file(thr, fd, |f| {
        if offset < 0 {
            return Err(AxError::InvalidInput);
        }
        let mut copy = |page: &mut [u8]| -> AxResult<usize> {
            let dst = unsafe {
                core::slice::from_raw_parts_mut(
                    page.as_mut_ptr() as *mut core::mem::MaybeUninit<u8>,
                    page.len(),
                )
            };
            crate::mm::copy_from_user(buf, dst)?;
            Ok(page.len())
        };
        if let Some(n) = f.inner().write_at_fast(offset as u64, len, &mut copy)? {
            return Ok(n as _);
        }
        let write = f.inner().write_at(VmBytes::new(buf, len), offset as _)?;
        Ok(write as _)
    })
}

pub fn sys_preadv(
    thr: &Thread,
    fd: c_int,
    iov: *const IoVec,
    iovcnt: usize,
    offset: __kernel_off_t,
) -> AxResult<isize> {
    sys_preadv2(thr, fd, iov, iovcnt, offset, 0)
}

pub fn sys_pwritev(
    thr: &Thread,
    fd: c_int,
    iov: *const IoVec,
    iovcnt: usize,
    offset: __kernel_off_t,
) -> AxResult<isize> {
    sys_pwritev2(thr, fd, iov, iovcnt, offset, 0)
}

#[inline(always)]
pub fn sys_preadv2(
    thr: &Thread,
    fd: c_int,
    iov: *const IoVec,
    iovcnt: usize,
    offset: __kernel_off_t,
    _flags: u32,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_preadv2 <= fd: {fd}, iovcnt: {iovcnt}, offset: {offset}, flags: {_flags}");
    with_positional_file(thr, fd, |f| {
        f.inner()
            .read_at(IoVectorBuf::new(iov, iovcnt)?.into_io(), offset as _)
            .map(|n| n as _)
    })
}

#[inline(always)]
pub fn sys_pwritev2(
    thr: &Thread,
    fd: c_int,
    iov: *const IoVec,
    iovcnt: usize,
    offset: __kernel_off_t,
    _flags: u32,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_pwritev2 <= fd: {fd}, iovcnt: {iovcnt}, offset: {offset}, flags: {_flags}");
    with_positional_file(thr, fd, |f| {
        if offset < 0 {
            return Err(AxError::InvalidInput);
        }
        f.inner()
            .write_at_prefix(PwritevIoVectorBuf::new(iov, iovcnt)?.into_io(), offset as _)
            .map(|n| n as _)
    })
}

enum SendFile {
    Direct(Arc<dyn FileLike>),
    Offset(Arc<File>, *mut u64),
}

impl SendFile {
    fn has_data(&self) -> bool {
        match self {
            SendFile::Direct(file) => file.poll(),
            SendFile::Offset(file, ..) => file.poll(),
        }
        .contains(IoEvents::IN)
    }

    fn read(&mut self, mut buf: &mut [u8]) -> AxResult<usize> {
        match self {
            SendFile::Direct(file) => file.read(&mut buf),
            SendFile::Offset(file, offset) => {
                let off = offset.vm_read()?;
                let bytes_read = file.inner().read_at(&mut buf, off)?;
                offset.vm_write(off + bytes_read as u64)?;
                Ok(bytes_read)
            }
        }
    }

    fn write(&mut self, mut buf: &[u8]) -> AxResult<usize> {
        match self {
            SendFile::Direct(file) => file.write(&mut buf),
            SendFile::Offset(file, offset) => {
                let off = offset.vm_read()?;
                let bytes_written = file.inner().write_at(buf, off)?;
                offset.vm_write(off + bytes_written as u64)?;
                Ok(bytes_written)
            }
        }
    }
}

fn do_send(mut src: SendFile, mut dst: SendFile, len: usize) -> AxResult<usize> {
    let mut buf = vec![0; 0x1000];
    let mut total_written = 0;
    let mut remaining = len;

    while remaining > 0 {
        if total_written > 0 && !src.has_data() {
            break;
        }
        let to_read = buf.len().min(remaining);
        let bytes_read = match src.read(&mut buf[..to_read]) {
            Ok(n) => n,
            Err(AxError::WouldBlock) if total_written > 0 => break,
            Err(e) => return Err(e),
        };
        if bytes_read == 0 {
            break;
        }

        let bytes_written = dst.write(&buf[..bytes_read])?;
        if bytes_written < bytes_read {
            break;
        }

        total_written += bytes_written;
        remaining -= bytes_written;
    }

    Ok(total_written)
}

pub fn sys_sendfile(out_fd: c_int, in_fd: c_int, offset: *mut u64, len: usize) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!(
        "sys_sendfile <= out_fd: {}, in_fd: {}, offset: {}, len: {}",
        out_fd,
        in_fd,
        !offset.is_null(),
        len
    );

    let src = if !offset.is_null() {
        if offset.vm_read()? > u32::MAX as u64 {
            return Err(AxError::InvalidInput);
        }
        SendFile::Offset(File::from_fd(in_fd)?, offset)
    } else {
        SendFile::Direct(get_file_like(in_fd)?)
    };

    let dst = SendFile::Direct(get_file_like(out_fd)?);

    do_send(src, dst, len).map(|n| n as _)
}

pub fn sys_copy_file_range(
    fd_in: c_int,
    off_in: *mut u64,
    fd_out: c_int,
    off_out: *mut u64,
    len: usize,
    _flags: u32,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!(
        "sys_copy_file_range <= fd_in: {}, off_in: {}, fd_out: {}, off_out: {}, len: {}, flags: {}",
        fd_in,
        !off_in.is_null(),
        fd_out,
        !off_out.is_null(),
        len,
        _flags
    );

    // TODO: check flags
    // TODO: check both regular files
    // TODO: check same file and overlap

    let src = if !off_in.is_null() {
        SendFile::Offset(File::from_fd(fd_in)?, off_in)
    } else {
        SendFile::Direct(get_file_like(fd_in)?)
    };

    let dst = if !off_out.is_null() {
        SendFile::Offset(File::from_fd(fd_out)?, off_out)
    } else {
        SendFile::Direct(get_file_like(fd_out)?)
    };

    do_send(src, dst, len).map(|n| n as _)
}

pub fn sys_splice(
    fd_in: c_int,
    off_in: *mut i64,
    fd_out: c_int,
    off_out: *mut i64,
    len: usize,
    _flags: u32,
) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!(
        "sys_splice <= fd_in: {}, off_in: {}, fd_out: {}, off_out: {}, len: {}, flags: {}",
        fd_in,
        !off_in.is_null(),
        fd_out,
        !off_out.is_null(),
        len,
        _flags
    );

    let mut has_pipe = false;

    if DummyFd::from_fd(fd_in).is_ok() || DummyFd::from_fd(fd_out).is_ok() {
        return Err(AxError::BadFileDescriptor);
    }

    let src = if !off_in.is_null() {
        if off_in.vm_read()? < 0 {
            return Err(AxError::InvalidInput);
        }
        SendFile::Offset(File::from_fd(fd_in)?, off_in.cast())
    } else {
        if let Ok(src) = Pipe::from_fd(fd_in) {
            if !src.is_read() {
                return Err(AxError::BadFileDescriptor);
            }
            has_pipe = true;
        }
        if let Ok(file) = File::from_fd(fd_in)
            && file.inner().is_path()
        {
            return Err(AxError::InvalidInput);
        }
        SendFile::Direct(get_file_like(fd_in)?)
    };

    let dst = if !off_out.is_null() {
        if off_out.vm_read()? < 0 {
            return Err(AxError::InvalidInput);
        }
        SendFile::Offset(File::from_fd(fd_out)?, off_out.cast())
    } else {
        if let Ok(dst) = Pipe::from_fd(fd_out) {
            if !dst.is_write() {
                return Err(AxError::BadFileDescriptor);
            }
            has_pipe = true;
        }
        if let Ok(file) = File::from_fd(fd_out)
            && file.inner().access(FileFlags::APPEND).is_ok()
        {
            return Err(AxError::InvalidInput);
        }
        let f = get_file_like(fd_out)?;
        f.write(&mut b"".as_slice())?;
        SendFile::Direct(f)
    };

    if !has_pipe {
        return Err(AxError::InvalidInput);
    }

    do_send(src, dst, len).map(|n| n as _)
}
