// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{borrow::Cow, string::ToString, sync::Arc};
use core::{
    ffi::c_int,
    hint::likely,
    sync::atomic::{AtomicBool, Ordering},
    task::Context,
};

use axerrno::{AxError, AxResult};
use axfs::{FS_CONTEXT, FsContext};
use axfs_ng_vfs::{Location, Metadata, NodeFlags, NodeType};
use axio::{IoBuf, IoBufMut, Read, Seek, SeekFrom, Write};
use axpoll::{IoEvents, Pollable};
use axsync::Mutex;
use axtask::future::{block_on, poll_io};
use linux_raw_sys::general::{AT_EMPTY_PATH, AT_FDCWD, AT_SYMLINK_NOFOLLOW};

use super::{FileLike, Kstat, flock::Flock, get_fd_object, get_file_like};
use crate::{
    file::{FdObject, IoDst, IoSrc},
    mm::{VmBytes, VmBytesMut},
};

pub fn with_fs<R>(dirfd: c_int, f: impl FnOnce(&mut FsContext) -> AxResult<R>) -> AxResult<R> {
    let mut fs = FS_CONTEXT.lock();
    if dirfd == AT_FDCWD {
        f(&mut fs)
    } else {
        let dir = Directory::from_fd(dirfd)?.inner.clone();
        f(&mut fs.with_current_dir(dir)?)
    }
}

pub fn with_fs_at<R>(
    dirfd: c_int,
    path: &str,
    f: impl FnOnce(&mut FsContext) -> AxResult<R>,
) -> AxResult<R> {
    with_fs(
        if path.starts_with('/') {
            AT_FDCWD
        } else {
            dirfd
        },
        f,
    )
}

pub enum ResolveAtResult {
    File(Location),
    Other(Arc<dyn FileLike>),
}

impl ResolveAtResult {
    pub fn into_file(self) -> Option<Location> {
        match self {
            Self::File(file) => Some(file),
            Self::Other(_) => None,
        }
    }

    pub fn location(&self) -> Option<&Location> {
        match self {
            Self::File(file) => Some(file),
            Self::Other(_) => None,
        }
    }

    pub fn stat(&self) -> AxResult<Kstat> {
        match self {
            Self::File(file) => file.metadata().map(|it| metadata_to_kstat(&it)),
            Self::Other(file_like) => file_like.stat(),
        }
    }
}

pub fn resolve_at(dirfd: c_int, path: Option<&str>, flags: u32) -> AxResult<ResolveAtResult> {
    match path {
        Some("") | None => {
            if flags & AT_EMPTY_PATH == 0 {
                return Err(AxError::NotFound);
            }
            let file_like = get_file_like(dirfd)?;
            Ok(if let Some(file) = file_like.downcast_ref::<File>() {
                ResolveAtResult::File(file.inner().backend()?.location().clone())
            } else if let Some(dir) = file_like.downcast_ref::<Directory>() {
                ResolveAtResult::File(dir.inner().clone())
            } else {
                ResolveAtResult::Other(file_like)
            })
        }
        Some(path) => with_fs_at(dirfd, path, |fs| {
            if flags & AT_SYMLINK_NOFOLLOW != 0 {
                fs.resolve_no_follow(path)
            } else {
                fs.resolve(path)
            }
            .map(ResolveAtResult::File)
        }),
    }
}

/// Resolves a path relative to `dirfd` while checking directories before lookup.
///
/// The callback runs for every directory whose entries are searched, including
/// directories traversed while resolving symlink targets.
/// An error returned by the callback aborts path resolution.
pub fn resolve_at_with_check(
    dirfd: c_int,
    path: Option<&str>,
    flags: u32,
    check_dir: &mut impl FnMut(&Location) -> AxResult<()>,
) -> AxResult<ResolveAtResult> {
    match path {
        Some("") | None => {
            if flags & AT_EMPTY_PATH == 0 {
                return Err(AxError::NotFound);
            }
            let file_like = get_file_like(dirfd)?;
            Ok(if let Some(file) = file_like.downcast_ref::<File>() {
                ResolveAtResult::File(file.inner().backend()?.location().clone())
            } else if let Some(dir) = file_like.downcast_ref::<Directory>() {
                ResolveAtResult::File(dir.inner().clone())
            } else {
                ResolveAtResult::Other(file_like)
            })
        }
        Some(path) => with_fs_at(dirfd, path, |fs| {
            if flags & AT_SYMLINK_NOFOLLOW != 0 {
                fs.resolve_no_follow_with_check(path, check_dir)
            } else {
                fs.resolve_with_check(path, check_dir)
            }
            .map(ResolveAtResult::File)
        }),
    }
}

pub fn metadata_to_kstat(metadata: &Metadata) -> Kstat {
    let ty = metadata.node_type as u8;
    let perm = metadata.mode.bits() as u32;
    let mode = ((ty as u32) << 12) | perm;
    Kstat {
        dev: metadata.device,
        ino: metadata.inode,
        mode,
        nlink: metadata.nlink as _,
        uid: metadata.uid,
        gid: metadata.gid,
        size: metadata.size,
        blksize: metadata.block_size as _,
        blocks: metadata.blocks,
        rdev: metadata.rdev,
        atime: metadata.atime,
        mtime: metadata.mtime,
        ctime: metadata.ctime,
    }
}

/// File wrapper for `axfs::fops::File`.
pub struct File {
    pub(super) flock: Flock,
    pub(super) ofd_locks: super::locks::OfdLocks,
    pub(crate) lease: Option<super::lease::Lease>,
    pub(crate) io_signals: super::async_io::IoSignals,
    inner: axfs::File,
    nonblock: AtomicBool,
    no_atime: bool,
    blocking: bool,
    /// `blocking && !no_atime`, the common regular-file I/O path.
    direct_io: bool,
    offset_lock: Mutex<()>,
}

impl File {
    pub fn new(inner: axfs::File) -> Self {
        Self::new_opened(inner, false, None)
    }

    pub(crate) fn new_opened(
        inner: axfs::File,
        no_atime: bool,
        lease: Option<super::lease::Lease>,
    ) -> Self {
        let blocking = inner.location().flags().contains(NodeFlags::BLOCKING);
        let direct_io = blocking && !no_atime;
        Self {
            flock: Flock::default(),
            ofd_locks: Default::default(),
            lease,
            io_signals: Default::default(),
            inner,
            nonblock: AtomicBool::new(false),
            no_atime,
            blocking,
            direct_io,
            offset_lock: Mutex::new(()),
        }
    }

    pub fn inner(&self) -> &axfs::File {
        &self.inner
    }

    fn is_blocking(&self) -> bool {
        self.blocking
    }

    #[inline(always)]
    fn read_inner<D: Write + IoBufMut + ?Sized>(&self, dst: &mut D) -> AxResult<usize> {
        if !self.no_atime {
            return self.inner.read(&mut *dst);
        }

        // axfs-ng marks the file's access time for update on `read`. Use
        // positional I/O for O_NOATIME and advance the shared cursor ourselves.
        let _offset = self.offset_lock.lock();
        let offset = (&self.inner).seek(SeekFrom::Current(0))?;
        let read = self.inner.read_at(&mut *dst, offset)?;
        (&self.inner).seek(SeekFrom::Start(offset.saturating_add(read as u64)))?;
        Ok(read)
    }

    #[inline(always)]
    fn write_inner<D: Read + IoBuf + ?Sized>(&self, src: &mut D) -> AxResult<usize> {
        if self.no_atime {
            let _offset = self.offset_lock.lock();
            Ok(self.inner.write(&mut *src)?)
        } else {
            Ok(self.inner.write(&mut *src)?)
        }
    }

    #[inline(never)]
    fn read_typed_slow<D: Write + IoBufMut + ?Sized>(&self, dst: &mut D) -> AxResult<usize> {
        if self.is_blocking() {
            self.read_inner(dst)
        } else {
            block_on(poll_io(self, IoEvents::IN, self.nonblocking(), || {
                self.read_inner(&mut *dst)
            }))
        }
    }

    #[inline(never)]
    fn write_typed_slow<D: Read + IoBuf + ?Sized>(&self, src: &mut D) -> AxResult<usize> {
        if self.is_blocking() {
            self.write_inner(src)
        } else {
            block_on(poll_io(self, IoEvents::OUT, self.nonblocking(), || {
                self.write_inner(&mut *src)
            }))
        }
    }

    /// Typed read avoids the `FileLike` and axio trait-object dispatch on the
    /// common regular-file syscall path.
    #[inline(always)]
    pub(crate) fn read_typed<D: Write + IoBufMut + ?Sized>(&self, dst: &mut D) -> AxResult<usize> {
        if likely(self.direct_io) {
            Ok(self.inner.read(&mut *dst)?)
        } else {
            self.read_typed_slow(dst)
        }
    }

    /// Typed write counterpart of [`Self::read_typed`].
    #[inline(always)]
    pub(crate) fn write_typed<D: Read + IoBuf + ?Sized>(&self, src: &mut D) -> AxResult<usize> {
        if likely(self.direct_io) {
            Ok(self.inner.write(&mut *src)?)
        } else {
            self.write_typed_slow(src)
        }
    }

    #[inline(always)]
    pub(crate) fn read_vm(&self, mut dst: VmBytesMut) -> AxResult<usize> {
        if likely(self.direct_io) {
            let ptr = dst.ptr;
            let mut copy = |data: &[u8]| -> AxResult<usize> {
                crate::mm::copy_to_user(ptr, data)?;
                Ok(data.len())
            };
            if let Some(n) = self.inner.read_cursor_fast(dst.len, &mut copy)? {
                return Ok(n);
            }
            Ok(self.inner.read(dst)?)
        } else {
            self.read_typed_slow(&mut dst)
        }
    }

    #[inline(always)]
    pub(crate) fn write_vm(&self, mut src: VmBytes) -> AxResult<usize> {
        if likely(self.direct_io) {
            Ok(self.inner.write(src)?)
        } else {
            self.write_typed_slow(&mut src)
        }
    }

    pub fn seek(&self, pos: SeekFrom) -> AxResult<u64> {
        if self.no_atime {
            let _offset = self.offset_lock.lock();
            Ok((&self.inner).seek(pos)?)
        } else {
            Ok((&self.inner).seek(pos)?)
        }
    }
}

fn path_for(loc: &Location) -> Cow<'static, str> {
    loc.absolute_path()
        .map_or_else(|_| "<error>".into(), |f| Cow::Owned(f.to_string()))
}

impl FileLike for File {
    fn read(&self, dst: &mut IoDst) -> AxResult<usize> {
        self.read_typed(dst)
    }

    fn write(&self, src: &mut IoSrc) -> AxResult<usize> {
        self.write_typed(src)
    }

    fn stat(&self) -> AxResult<Kstat> {
        Ok(metadata_to_kstat(&self.inner().location().metadata()?))
    }

    fn ioctl(&self, cmd: u32, arg: usize) -> AxResult<usize> {
        self.inner().backend()?.location().ioctl(cmd, arg)
    }

    fn set_nonblocking(&self, flag: bool) -> AxResult {
        self.nonblock.store(flag, Ordering::Release);
        Ok(())
    }

    fn nonblocking(&self) -> bool {
        self.nonblock.load(Ordering::Acquire)
    }

    fn is_path_only(&self) -> bool {
        self.inner.is_path()
    }

    fn path(&self) -> Cow<'_, str> {
        path_for(self.inner.location())
    }

    fn from_fd(fd: c_int) -> AxResult<Arc<Self>>
    where
        Self: Sized + 'static,
    {
        match get_fd_object(fd)? {
            FdObject::File(file) => Ok(file),
            FdObject::Other(any) => Err(if any.is::<Directory>() {
                AxError::IsADirectory
            } else {
                AxError::BrokenPipe
            }),
        }
    }
}
impl Pollable for File {
    fn poll(&self) -> IoEvents {
        // Regular files are always ready for reads and writes; skip the VFS
        // backend dispatch on this common select/poll path.
        if self.inner().location().node_type() == NodeType::RegularFile {
            IoEvents::IN | IoEvents::OUT
        } else {
            self.inner().location().poll()
        }
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        self.inner().location().register(context, events);
    }

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents) {
        self.inner().location().unregister(waker, events);
    }
}

/// Directory wrapper for `axfs::fops::Directory`.
pub struct Directory {
    pub(super) flock: Flock,
    inner: Location,
    pub offset: Mutex<u64>,
    path_only: bool,
}

impl Directory {
    /// Creates a directory descriptor, recording whether it was opened with `O_PATH`.
    pub fn new(inner: Location, path_only: bool) -> Self {
        Self {
            flock: Flock::default(),
            inner,
            offset: Mutex::new(0),
            path_only,
        }
    }

    /// Get the inner node of the directory.
    pub fn inner(&self) -> &Location {
        &self.inner
    }
}

impl FileLike for Directory {
    fn read(&self, _dst: &mut IoDst) -> AxResult<usize> {
        Err(AxError::IsADirectory)
    }

    fn write(&self, _src: &mut IoSrc) -> AxResult<usize> {
        Err(AxError::BadFileDescriptor)
    }

    fn stat(&self) -> AxResult<Kstat> {
        Ok(metadata_to_kstat(&self.inner.metadata()?))
    }

    fn path(&self) -> Cow<'_, str> {
        path_for(&self.inner)
    }

    fn is_path_only(&self) -> bool {
        self.path_only
    }

    fn from_fd(fd: c_int) -> AxResult<Arc<Self>> {
        match get_fd_object(fd)? {
            FdObject::File(_) => Err(AxError::NotADirectory),
            FdObject::Other(any) => any.downcast_arc().map_err(|_| AxError::NotADirectory),
        }
    }
}
impl Pollable for Directory {
    fn poll(&self) -> IoEvents {
        IoEvents::IN | IoEvents::OUT
    }

    fn register(&self, _context: &mut Context<'_>, _events: IoEvents) {}
}
