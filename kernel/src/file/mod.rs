pub(crate) mod async_io;
pub mod epoll;
pub mod event;
pub(crate) mod flock;
mod fs;
pub(crate) mod lease;
pub(crate) mod locks;
mod net;
mod pidfd;
mod pipe;
pub mod signalfd;

use alloc::{borrow::Cow, sync::Arc};
use core::{ffi::c_int, time::Duration};

use axerrno::{AxError, AxResult};
use axfs::{FS_CONTEXT, OpenOptions};
use axfs_ng_vfs::DeviceId;
use axio::prelude::*;
use axpoll::Pollable;
use axtask::current;
use downcast_rs::{DowncastSync, impl_downcast};
use flatten_objects::FlattenObjects;
use linux_raw_sys::general::{RLIMIT_NOFILE, stat, statx, statx_timestamp};
use spin::RwLock;

pub use self::{
    fs::{
        Directory, File, ResolveAtResult, resolve_at, resolve_at_with_check, with_fs, with_fs_at,
    },
    net::Socket,
    pidfd::PidFd,
    pipe::Pipe,
};
use crate::task::{AX_FILE_LIMIT, AsThread, Thread};

#[derive(Debug, Clone, Copy)]
pub struct Kstat {
    pub dev: u64,
    pub ino: u64,
    pub nlink: u32,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub size: u64,
    pub blksize: u32,
    pub blocks: u64,
    pub rdev: DeviceId,
    pub atime: Duration,
    pub mtime: Duration,
    pub ctime: Duration,
}

impl Default for Kstat {
    fn default() -> Self {
        Self {
            dev: 0,
            ino: 1,
            nlink: 1,
            mode: 0,
            uid: 1,
            gid: 1,
            size: 0,
            blksize: 4096,
            blocks: 0,
            rdev: DeviceId::default(),
            atime: Duration::default(),
            mtime: Duration::default(),
            ctime: Duration::default(),
        }
    }
}

impl From<Kstat> for stat {
    fn from(value: Kstat) -> Self {
        // SAFETY: valid for stat
        let mut stat: stat = unsafe { core::mem::zeroed() };
        stat.st_dev = value.dev as _;
        stat.st_ino = value.ino as _;
        stat.st_nlink = value.nlink as _;
        stat.st_mode = value.mode as _;
        stat.st_uid = value.uid as _;
        stat.st_gid = value.gid as _;
        stat.st_size = value.size as _;
        stat.st_blksize = value.blksize as _;
        stat.st_blocks = value.blocks as _;
        stat.st_rdev = value.rdev.0 as _;

        stat.st_atime = value.atime.as_secs() as _;
        stat.st_atime_nsec = value.atime.subsec_nanos() as _;
        stat.st_mtime = value.mtime.as_secs() as _;
        stat.st_mtime_nsec = value.mtime.subsec_nanos() as _;
        stat.st_ctime = value.ctime.as_secs() as _;
        stat.st_ctime_nsec = value.ctime.subsec_nanos() as _;

        stat
    }
}

impl From<Kstat> for statx {
    fn from(value: Kstat) -> Self {
        // SAFETY: valid for statx
        let mut statx: statx = unsafe { core::mem::zeroed() };
        statx.stx_blksize = value.blksize as _;
        statx.stx_attributes = value.mode as _;
        statx.stx_nlink = value.nlink as _;
        statx.stx_uid = value.uid as _;
        statx.stx_gid = value.gid as _;
        statx.stx_mode = value.mode as _;
        statx.stx_ino = value.ino as _;
        statx.stx_size = value.size as _;
        statx.stx_blocks = value.blocks as _;
        statx.stx_rdev_major = value.rdev.major();
        statx.stx_rdev_minor = value.rdev.minor();

        fn time_to_statx(time: &Duration) -> statx_timestamp {
            statx_timestamp {
                tv_sec: time.as_secs() as _,
                tv_nsec: time.subsec_nanos() as _,
                __reserved: 0,
            }
        }
        statx.stx_atime = time_to_statx(&value.atime);
        statx.stx_ctime = time_to_statx(&value.ctime);
        statx.stx_mtime = time_to_statx(&value.mtime);

        statx.stx_dev_major = (value.dev >> 32) as _;
        statx.stx_dev_minor = value.dev as _;

        statx
    }
}

pub trait WriteBuf: Write + IoBufMut {}
impl<T: Write + IoBufMut> WriteBuf for T {}
pub type IoDst<'a> = dyn WriteBuf + 'a;

pub trait ReadBuf: Read + IoBuf {}
impl<T: Read + IoBuf> ReadBuf for T {}
pub type IoSrc<'a> = dyn ReadBuf + 'a;

#[allow(dead_code)]
pub trait FileLike: Pollable + DowncastSync {
    fn read(&self, _dst: &mut IoDst) -> AxResult<usize> {
        Err(AxError::InvalidInput)
    }

    fn write(&self, _src: &mut IoSrc) -> AxResult<usize> {
        Err(AxError::InvalidInput)
    }

    fn stat(&self) -> AxResult<Kstat> {
        Ok(Kstat::default())
    }

    fn path(&self) -> Cow<'_, str>;

    fn ioctl(&self, _cmd: u32, _arg: usize) -> AxResult<usize> {
        Err(AxError::NotATty)
    }

    fn nonblocking(&self) -> bool {
        false
    }

    /// Reports whether this descriptor has O_PATH-style semantics for fd type checks.
    fn is_path_only(&self) -> bool {
        false
    }

    fn set_nonblocking(&self, _nonblocking: bool) -> AxResult {
        Ok(())
    }

    fn from_fd(fd: c_int) -> AxResult<Arc<Self>>
    where
        Self: Sized + 'static,
    {
        get_file_like(fd)?
            .downcast_arc()
            .map_err(|_| AxError::InvalidInput)
    }

    fn add_to_fd_table(self, cloexec: bool) -> AxResult<c_int>
    where
        Self: Sized + 'static,
    {
        add_file_like(Arc::new(self), cloexec)
    }
}
impl_downcast!(sync FileLike);

#[derive(Clone)]
pub struct FileDescriptor {
    pub inner: Arc<dyn FileLike>,
    regular: Option<Arc<File>>,
    pub cloexec: bool,
}

impl FileDescriptor {
    fn new(inner: Arc<dyn FileLike>, cloexec: bool) -> Self {
        let regular = inner.clone().downcast_arc::<File>().ok();
        Self {
            inner,
            regular,
            cloexec,
        }
    }

    pub(crate) fn close(self) {
        locks::release_on_close(
            self.inner.as_ref(),
            current().as_thread().proc_data.proc.pid(),
        );
    }
}

pub(crate) type FdTable = RwLock<FlattenObjects<FileDescriptor, AX_FILE_LIMIT>>;

pub(crate) fn current_fd_table() -> Arc<FdTable> {
    current().as_thread().fd_table()
}

/// A resolved descriptor, retaining the concrete regular-file handle when
/// possible so hot I/O syscalls can bypass object and buffer trait dispatch.
pub enum FdObject {
    File(Arc<File>),
    Other(Arc<dyn FileLike>),
}

/// Borrowed descriptor resolved for the duration of one syscall.
pub enum FdObjectRef<'a> {
    File(&'a File),
    Other(&'a dyn FileLike),
}

/// Clears the current task's owner-only fd lookup cache.
#[inline(always)]
pub(crate) fn clear_current_fd_cache() {
    current().as_thread().clear_fd_cache();
}

#[inline(always)]
fn call_fd_object<R>(
    desc: &FileDescriptor,
    f: impl FnOnce(FdObjectRef<'_>) -> AxResult<R>,
) -> AxResult<R> {
    match &desc.regular {
        Some(file) => f(FdObjectRef::File(file)),
        None => f(FdObjectRef::Other(desc.inner.as_ref())),
    }
}

/// Borrow an fd for one syscall, using the owner-only cache when the table is
/// private to the current task.
#[inline(always)]
pub fn with_fd_object<R>(
    thread: &Thread,
    fd: c_int,
    f: impl FnOnce(FdObjectRef<'_>) -> AxResult<R>,
) -> AxResult<R> {
    if let Some(ptr) = thread.cached_fd(fd) {
        // SAFETY: the unshared table cannot be mutated between owner
        // syscalls; the cache is cleared before any fd-mutating syscall.
        return call_fd_object(unsafe { &*ptr }, f);
    }
    if !thread.files_are_shared()
        && let Some(table) = thread.current_fd_table_ptr()
    {
        let guard = table.read();
        let Some(desc) = guard.get(fd as usize) else {
            return Err(AxError::BadFileDescriptor);
        };
        let ptr = desc as *const FileDescriptor;
        drop(guard);
        thread.set_cached_fd(fd, ptr);
        // SAFETY: same owner-only table lifetime invariant as above.
        return call_fd_object(unsafe { &*ptr }, f);
    }
    match get_fd_object(fd)? {
        FdObject::File(file) => f(FdObjectRef::File(&file)),
        FdObject::Other(file) => f(FdObjectRef::Other(file.as_ref())),
    }
}

/// Get a file-like object by `fd`.
pub fn get_file_like(fd: c_int) -> AxResult<Arc<dyn FileLike>> {
    let curr = current();
    let thread = curr.as_thread();
    if let Some(ptr) = thread.cached_fd(fd) {
        // SAFETY: the owner-only fd table cannot be mutated between its
        // syscalls; the cache is cleared before any fd-mutating syscall.
        return Ok(unsafe { (*ptr).inner.clone() });
    }
    if !thread.files_are_shared()
        && let Some(table) = thread.current_fd_table_ptr()
    {
        let guard = table.read();
        let Some(desc) = guard.get(fd as usize) else {
            return Err(AxError::BadFileDescriptor);
        };
        let ptr = desc as *const FileDescriptor;
        drop(guard);
        thread.set_cached_fd(fd, ptr);
        // SAFETY: same owner-only table lifetime invariant as above.
        return Ok(unsafe { (*ptr).inner.clone() });
    }
    thread
        .with_current_fd_table(|table| table.read().get(fd as usize).map(|fd| fd.inner.clone()))
        .flatten()
        .ok_or(AxError::BadFileDescriptor)
}

/// Get an fd as a concrete regular-file handle when it is one.
#[inline(always)]
pub fn get_fd_object(fd: c_int) -> AxResult<FdObject> {
    current()
        .as_thread()
        .with_current_fd_table(|table| {
            let guard = table.read();
            let desc = guard.get(fd as usize)?;
            Some(match &desc.regular {
                Some(file) => FdObject::File(file.clone()),
                None => FdObject::Other(desc.inner.clone()),
            })
        })
        .flatten()
        .ok_or(AxError::BadFileDescriptor)
}

/// Add a file to the file descriptor table.
pub fn add_file_like(f: Arc<dyn FileLike>, cloexec: bool) -> AxResult<c_int> {
    let curr = current();
    let thread = curr.as_thread();
    let max_nofile = thread.proc_data.rlim.read()[RLIMIT_NOFILE].current;
    let fd = thread
        .with_current_fd_table(|files| {
            let mut table = files.write();
            if table.count() as u64 >= max_nofile {
                return Err(AxError::TooManyOpenFiles);
            }
            let entry = FileDescriptor::new(f, cloexec);
            table.add(entry).map_err(|_| AxError::TooManyOpenFiles)
        })
        .ok_or(AxError::TooManyOpenFiles)??;
    thread.clear_fd_cache();
    Ok(fd as c_int)
}

/// Close a file by `fd`.
pub fn close_file_like(fd: c_int) -> AxResult {
    let curr = current();
    let thread = curr.as_thread();
    let f = thread
        .with_current_fd_table(|files| files.write().remove(fd as usize))
        .flatten()
        .ok_or(AxError::BadFileDescriptor)?;
    thread.clear_fd_cache();
    #[cfg(debug_assertions)]
    debug!("close_file_like <= count: {}", Arc::strong_count(&f.inner));
    f.close();
    Ok(())
}

pub fn add_stdio(fd_table: &mut FlattenObjects<FileDescriptor, AX_FILE_LIMIT>) -> AxResult<()> {
    assert_eq!(fd_table.count(), 0);
    let cx = FS_CONTEXT.lock();
    let open = |options: &mut OpenOptions| {
        AxResult::Ok(Arc::new(File::new(
            options.open(&cx, "/dev/console")?.into_file()?,
        )))
    };

    let tty_in = open(OpenOptions::new().read(true).write(false))?;
    let tty_out = open(OpenOptions::new().read(false).write(true))?;
    fd_table
        .add(FileDescriptor::new(tty_in, false))
        .map_err(|_| AxError::TooManyOpenFiles)?;
    fd_table
        .add(FileDescriptor::new(tty_out.clone(), false))
        .map_err(|_| AxError::TooManyOpenFiles)?;
    fd_table
        .add(FileDescriptor::new(tty_out, false))
        .map_err(|_| AxError::TooManyOpenFiles)?;

    Ok(())
}
