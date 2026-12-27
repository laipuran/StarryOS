// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
pub(crate) mod async_io;
pub mod epoll;
pub mod event;
pub(crate) mod fast_tmp_cache;
pub(crate) mod flock;
mod fs;
pub(crate) mod lease;
pub(crate) mod locks;
mod net;
mod pidfd;
mod pipe;
pub mod signalfd;

use alloc::{borrow::Cow, sync::Arc};
use core::{ffi::c_int, mem::MaybeUninit, time::Duration};

use axerrno::{AxError, AxResult};
use axfs::{FS_CONTEXT, OpenOptions};
use axfs_ng_vfs::DeviceId;
use axio::prelude::*;
use axpoll::Pollable;
use axtask::current;
use downcast_rs::{DowncastSync, impl_downcast};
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

const FD_TABLE_WORDS: usize = AX_FILE_LIMIT.div_ceil(64);

/// Fixed-size descriptor table with a plain word bitmap so select/poll can
/// validate requested descriptors a word at a time instead of looking up
/// each bit through a generic bitmap structure.
pub(crate) struct FdTableInner {
    entries: [MaybeUninit<FileDescriptor>; AX_FILE_LIMIT],
    assigned: [u64; FD_TABLE_WORDS],
    count: usize,
}

impl FdTableInner {
    pub const fn new() -> Self {
        Self {
            entries: [const { MaybeUninit::uninit() }; AX_FILE_LIMIT],
            assigned: [0; FD_TABLE_WORDS],
            count: 0,
        }
    }

    #[inline]
    pub const fn count(&self) -> usize {
        self.count
    }

    #[inline]
    pub const fn capacity(&self) -> usize {
        AX_FILE_LIMIT
    }

    #[inline(always)]
    pub fn is_assigned(&self, id: usize) -> bool {
        id < AX_FILE_LIMIT && (self.assigned[id >> 6] >> (id & 63)) & 1 != 0
    }

    #[inline(always)]
    pub fn get(&self, id: usize) -> Option<&FileDescriptor> {
        if self.is_assigned(id) {
            // SAFETY: assigned entries are initialized by `add`/`add_at`.
            unsafe { Some(self.entries[id].assume_init_ref()) }
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn get_mut(&mut self, id: usize) -> Option<&mut FileDescriptor> {
        if self.is_assigned(id) {
            // SAFETY: assigned entries are initialized by `add`/`add_at`.
            unsafe { Some(self.entries[id].assume_init_mut()) }
        } else {
            None
        }
    }

    #[inline]
    fn first_free(&self) -> Option<usize> {
        for (index, word) in self.assigned.iter().enumerate() {
            let free = !*word;
            if free != 0 {
                let id = (index << 6) + free.trailing_zeros() as usize;
                if id < AX_FILE_LIMIT {
                    return Some(id);
                }
            }
        }
        None
    }

    pub fn add(&mut self, value: FileDescriptor) -> Result<usize, FileDescriptor> {
        let Some(id) = self.first_free() else {
            return Err(value);
        };
        self.assigned[id >> 6] |= 1u64 << (id & 63);
        self.entries[id].write(value);
        self.count += 1;
        Ok(id)
    }

    pub fn add_at(&mut self, id: usize, value: FileDescriptor) -> Result<usize, FileDescriptor> {
        if id >= AX_FILE_LIMIT || self.is_assigned(id) {
            return Err(value);
        }
        self.assigned[id >> 6] |= 1u64 << (id & 63);
        self.entries[id].write(value);
        self.count += 1;
        Ok(id)
    }

    /// Mirrors the generic descriptor container API.
    #[allow(dead_code)]
    pub fn add_or_replace_at(
        &mut self,
        id: usize,
        value: FileDescriptor,
    ) -> Result<usize, Option<FileDescriptor>> {
        if id >= AX_FILE_LIMIT {
            return Err(None);
        }
        if self.is_assigned(id) {
            // SAFETY: assigned entries are initialized.
            let old = unsafe { self.entries[id].assume_init_read() };
            self.entries[id].write(value);
            return Err(Some(old));
        }
        self.assigned[id >> 6] |= 1u64 << (id & 63);
        self.entries[id].write(value);
        self.count += 1;
        Ok(id)
    }

    pub fn remove(&mut self, id: usize) -> Option<FileDescriptor> {
        if !self.is_assigned(id) {
            return None;
        }
        self.assigned[id >> 6] &= !(1u64 << (id & 63));
        self.count -= 1;
        // SAFETY: the entry was initialized and its bitmap bit is cleared.
        Some(unsafe { self.entries[id].assume_init_read() })
    }

    pub fn ids(&self) -> FdIds<'_> {
        FdIds {
            words: &self.assigned,
            front: 0,
            back: AX_FILE_LIMIT,
        }
    }

    /// Validates the requested descriptor bitmaps and returns the first
    /// descriptor when every set bit refers to the same open file object.
    ///
    /// `union_word(word)` returns the OR of the read/write/except bitmaps for
    /// one 64-descriptor word. Missing descriptors yield `EBADF`; differing
    /// file objects yield `Ok(None)` so callers take the general poll path.
    pub(crate) fn scan_same_file(
        &self,
        word_len: usize,
        union_word: impl Fn(usize) -> u64,
    ) -> AxResult<Option<&FileDescriptor>> {
        debug_assert!(word_len <= FD_TABLE_WORDS);
        for word in 0..word_len {
            if union_word(word) & !self.assigned[word] != 0 {
                return Err(AxError::BadFileDescriptor);
            }
        }

        let mut first: Option<&FileDescriptor> = None;
        for word in 0..word_len {
            let bits = union_word(word);
            if bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                let fd = (word << 6) + bit;
                // SAFETY: the bitmap validation above proved this slot is
                // assigned and therefore initialized.
                first = Some(unsafe { self.entries[fd].assume_init_ref() });
                break;
            }
        }
        let Some(first) = first else {
            return Ok(None);
        };

        if let Some(first_file) = first.regular.as_ref() {
            for word in 0..word_len {
                let mut bits = union_word(word);
                let base = word << 6;
                while bits != 0 {
                    let bit = bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    let fd = base + bit;
                    // SAFETY: the bitmap validation above proved this slot is
                    // assigned and therefore initialized.
                    let entry = unsafe { self.entries[fd].assume_init_ref() };
                    match &entry.regular {
                        Some(file) if Arc::ptr_eq(first_file, file) => {}
                        _ => return Ok(None),
                    }
                }
            }
        } else {
            let first_key = Arc::as_ptr(&first.inner) as *const () as usize;
            for word in 0..word_len {
                let mut bits = union_word(word);
                let base = word << 6;
                while bits != 0 {
                    let bit = bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    let fd = base + bit;
                    // SAFETY: the bitmap validation above proved this slot is
                    // assigned and therefore initialized.
                    let entry = unsafe { self.entries[fd].assume_init_ref() };
                    if entry.regular.is_some()
                        || Arc::as_ptr(&entry.inner) as *const () as usize != first_key
                    {
                        return Ok(None);
                    }
                }
            }
        }
        Ok(Some(first))
    }
}

impl Default for FdTableInner {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for FdTableInner {
    fn clone(&self) -> Self {
        let mut cloned = Self::new();
        cloned.count = self.count;
        cloned.assigned = self.assigned;
        for id in self.ids() {
            // SAFETY: assigned entries are initialized.
            let entry = unsafe { self.entries[id].assume_init_ref() };
            cloned.entries[id].write(entry.clone());
        }
        cloned
    }
}

impl Drop for FdTableInner {
    fn drop(&mut self) {
        let assigned = self.assigned;
        let ids = FdIds {
            words: &assigned,
            front: 0,
            back: AX_FILE_LIMIT,
        };
        for id in ids {
            // SAFETY: each assigned entry is dropped exactly once.
            unsafe { self.entries[id].assume_init_drop() };
        }
    }
}

/// Iterator over assigned descriptor numbers in ascending order.
pub(crate) struct FdIds<'a> {
    words: &'a [u64],
    front: usize,
    back: usize,
}

impl Iterator for FdIds<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        while self.front < self.back {
            let word_index = self.front >> 6;
            let word_start = word_index << 6;
            let mut word = self.words[word_index] & (!0u64 << (self.front & 63));
            if self.back <= word_start + 64 {
                let rem = self.back - word_start;
                if rem < 64 {
                    word &= (1u64 << rem) - 1;
                }
            }
            if word != 0 {
                let bit = word.trailing_zeros() as usize;
                self.front = word_start + bit + 1;
                return Some(word_start + bit);
            }
            self.front = word_start + 64;
        }
        None
    }
}

impl DoubleEndedIterator for FdIds<'_> {
    #[inline]
    fn next_back(&mut self) -> Option<usize> {
        while self.front < self.back {
            let last = self.back - 1;
            let word_index = last >> 6;
            let word_start = word_index << 6;
            let offset = last & 63;
            let mut word = self.words[word_index]
                & if offset == 63 {
                    !0
                } else {
                    (1u64 << (offset + 1)) - 1
                };
            if self.front >= word_start {
                let skip = self.front - word_start;
                if skip != 0 {
                    word &= !0u64 << skip;
                }
            }
            if word != 0 {
                let bit = 63 - word.leading_zeros() as usize;
                self.back = word_start + bit;
                return Some(word_start + bit);
            }
            self.back = word_start;
        }
        None
    }
}

pub(crate) type FdTable = RwLock<FdTableInner>;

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

pub fn add_stdio(fd_table: &mut FdTableInner) -> AxResult<()> {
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
