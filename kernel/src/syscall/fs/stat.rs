// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::vec::Vec;
use core::{
    ffi::{c_char, c_int},
    mem::MaybeUninit,
    ptr, slice, str,
};

use axerrno::{AxError, AxResult};
use axfs::FS_CONTEXT;
use axfs_ng_vfs::{Location, NodeType, path::MAX_NAME_LEN};
use axtask::current;
use linux_raw_sys::general::{
    __kernel_fsid_t, AT_EACCESS, AT_EMPTY_PATH, AT_NO_AUTOMOUNT, AT_STATX_SYNC_TYPE,
    AT_SYMLINK_NOFOLLOW, MS_RDONLY, PIPEFS_MAGIC, R_OK, STATX__RESERVED, W_OK, X_OK, stat, statfs,
    statx,
};
use memory_addr::PAGE_SIZE_4K;
use starry_vm::{VmMutPtr, VmPtr, vm_read_slice};

use crate::{
    file::{
        Directory, FdObjectRef, File, FileLike, Kstat, Pipe, get_file_like, resolve_at,
        resolve_at_with_check, with_fd_object,
    },
    mm::vm_load_string,
    task::{AsThread, Thread},
};

const STAT_FLAGS: u32 = AT_SYMLINK_NOFOLLOW | AT_NO_AUTOMOUNT | AT_EMPTY_PATH | AT_STATX_SYNC_TYPE;

const INLINE_PATH_CAP: usize = 128;

/// Stack storage for a loaded path argument, avoiding heap allocation for
/// common short paths.
pub(super) struct UserPathBuf {
    inline: [MaybeUninit<u8>; INLINE_PATH_CAP],
    inline_len: usize,
    heap: Option<Vec<u8>>,
}

impl UserPathBuf {
    #[inline]
    pub(super) fn new() -> Self {
        Self {
            inline: [MaybeUninit::uninit(); INLINE_PATH_CAP],
            inline_len: 0,
            heap: None,
        }
    }

    fn append(&mut self, bytes: &[u8]) {
        if let Some(buf) = &mut self.heap {
            buf.extend_from_slice(bytes);
            return;
        }
        let len = self.inline_len;
        if len + bytes.len() <= INLINE_PATH_CAP {
            // SAFETY: destination has capacity for `bytes` and source is valid.
            unsafe {
                ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    self.inline.as_mut_ptr().cast::<u8>().add(len),
                    bytes.len(),
                );
            }
            self.inline_len = len + bytes.len();
        } else {
            let mut buf = Vec::with_capacity((len + bytes.len()).max(256));
            // SAFETY: the first `len` bytes were initialized previously.
            unsafe {
                buf.extend_from_slice(slice::from_raw_parts(
                    self.inline.as_ptr().cast::<u8>(),
                    len,
                ));
            }
            buf.extend_from_slice(bytes);
            self.heap = Some(buf);
        }
    }

    /// Loads a NUL-terminated path argument without allocating for short paths.
    ///
    /// Reads are bounded to the next 32-byte boundary so a short string near the
    /// end of a page does not touch the following page.
    pub(super) fn load(&mut self, path: *const c_char) -> AxResult<Option<&str>> {
        let Some(path) = path.nullable() else {
            return Ok(None);
        };
        const MAX_BYTES: usize = 131072;
        const CHUNK_MAX: usize = 256;
        const FIRST_CHUNK: usize = 64;

        let start = path as usize;
        let mut offset = 0usize;
        loop {
            let cur = start.wrapping_add(offset);
            // Keep every read inside the current user page; otherwise a path
            // ending just before an unmapped next page would spuriously fault.
            let page_left = 4096 - (cur & 0xfff);
            let chunk_limit = if offset == 0 { FIRST_CHUNK } else { CHUNK_MAX };
            let len = page_left.min(chunk_limit);
            let mut buf = [MaybeUninit::<u8>::uninit(); CHUNK_MAX];
            vm_read_slice(cur as *const u8, &mut buf[..len])?;
            // SAFETY: `vm_read_slice` initialized the first `len` bytes.
            let chunk = unsafe { slice::from_raw_parts(buf.as_ptr().cast::<u8>(), len) };
            if let Some(pos) = chunk.iter().position(|&b| b == 0) {
                if offset == 0 && pos == 0 {
                    return Ok(Some(""));
                }
                if offset + pos >= MAX_BYTES {
                    return Err(AxError::NameTooLong);
                }
                self.append(&chunk[..pos]);
                break;
            }
            if offset + len >= MAX_BYTES {
                return Err(AxError::NameTooLong);
            }
            self.append(chunk);
            offset += len;
        }
        if let Some(buf) = &self.heap {
            let text = str::from_utf8(buf).map_err(|_| AxError::IllegalBytes)?;
            Ok(Some(text))
        } else {
            // SAFETY: the first `inline_len` bytes were initialized above.
            let bytes = unsafe {
                slice::from_raw_parts(self.inline.as_ptr().cast::<u8>(), self.inline_len)
            };
            let text = str::from_utf8(bytes).map_err(|_| AxError::IllegalBytes)?;
            Ok(Some(text))
        }
    }
}

fn stat_with_path(thr: &Thread, dirfd: c_int, path: Option<&str>, flags: u32) -> AxResult<Kstat> {
    match path {
        None | Some("") => {
            if flags & AT_EMPTY_PATH == 0 {
                return Err(AxError::NotFound);
            }
            with_fd_object(thr, dirfd, |obj| match obj {
                FdObjectRef::File(file) => file.stat(),
                FdObjectRef::Other(file) => file.stat(),
            })
        }
        Some(path) => resolve_at(dirfd, Some(path), flags)?.stat(),
    }
}

/// Get the file metadata by `path` and write into `statbuf`.
///
/// Return 0 if success.
#[cfg(target_arch = "x86_64")]
pub fn sys_stat(path: *const c_char, statbuf: *mut stat) -> AxResult<isize> {
    use linux_raw_sys::general::AT_FDCWD;

    sys_fstatat(current().as_thread(), AT_FDCWD, path, statbuf, 0)
}

/// Get file metadata by `fd` and write into `statbuf`.
///
/// Return 0 if success.
pub fn sys_fstat(thr: &Thread, fd: i32, statbuf: *mut stat) -> AxResult<isize> {
    let kstat = with_fd_object(thr, fd, |obj| match obj {
        FdObjectRef::File(file) => file.stat(),
        FdObjectRef::Other(file) => file.stat(),
    })?;
    statbuf.vm_write(kstat.into())?;
    Ok(0)
}

/// Get the metadata of the symbolic link and write into `buf`.
///
/// Return 0 if success.
#[cfg(target_arch = "x86_64")]
pub fn sys_lstat(path: *const c_char, statbuf: *mut stat) -> AxResult<isize> {
    use linux_raw_sys::general::{AT_FDCWD, AT_SYMLINK_NOFOLLOW};

    sys_fstatat(
        current().as_thread(),
        AT_FDCWD,
        path,
        statbuf,
        AT_SYMLINK_NOFOLLOW,
    )
}

pub fn sys_fstatat(
    thr: &Thread,
    dirfd: i32,
    path: *const c_char,
    statbuf: *mut stat,
    flags: u32,
) -> AxResult<isize> {
    if flags & !STAT_FLAGS != 0 {
        return Err(AxError::InvalidInput);
    }
    let mut path_buf = UserPathBuf::new();
    let path = path_buf.load(path)?;

    #[cfg(debug_assertions)]
    debug!("sys_fstatat <= dirfd: {dirfd}, path: {path:?}, flags: {flags}");

    let kstat = stat_with_path(thr, dirfd, path, flags)?;
    statbuf.vm_write(kstat.into())?;

    Ok(0)
}

pub fn sys_statx(
    thr: &Thread,
    dirfd: c_int,
    path: *const c_char,
    flags: u32,
    mask: u32,
    statxbuf: *mut statx,
) -> AxResult<isize> {
    if flags & !STAT_FLAGS != 0
        || flags & AT_STATX_SYNC_TYPE == AT_STATX_SYNC_TYPE
        || mask & STATX__RESERVED != 0
    {
        return Err(AxError::InvalidInput);
    }
    // `statx()` uses pathname, dirfd, and flags to identify the target
    // file in one of the following ways:

    // An absolute pathname(situation 1)
    //        If pathname begins with a slash, then it is an absolute
    //        pathname that identifies the target file.  In this case,
    //        dirfd is ignored.

    // A relative pathname(situation 2)
    //        If pathname is a string that begins with a character other
    //        than a slash and dirfd is AT_FDCWD, then pathname is a
    //        relative pathname that is interpreted relative to the
    //        process's current working directory.

    // A directory-relative pathname(situation 3)
    //        If pathname is a string that begins with a character other
    //        than a slash and dirfd is a file descriptor that refers to
    //        a directory, then pathname is a relative pathname that is
    //        interpreted relative to the directory referred to by dirfd.
    //        (See openat(2) for an explanation of why this is useful.)

    // By file descriptor(situation 4)
    //        If pathname is an empty string (or NULL since Linux 6.11)
    //        and the AT_EMPTY_PATH flag is specified in flags (see
    //        below), then the target file is the one referred to by the
    //        file descriptor dirfd.

    let mut path_buf = UserPathBuf::new();
    let path = path_buf.load(path)?;
    #[cfg(debug_assertions)]
    debug!("sys_statx <= dirfd: {dirfd}, path: {path:?}, flags: {flags}");

    let kstat = stat_with_path(thr, dirfd, path, flags)?;
    statxbuf.vm_write(kstat.into())?;

    Ok(0)
}

#[cfg(target_arch = "x86_64")]
pub fn sys_access(path: *const c_char, mode: u32) -> AxResult<isize> {
    use linux_raw_sys::general::AT_FDCWD;

    sys_faccessat2(AT_FDCWD, path, mode, 0)
}

pub fn sys_faccessat2(dirfd: c_int, path: *const c_char, mode: u32, flags: u32) -> AxResult<isize> {
    if flags & !(AT_EACCESS | AT_SYMLINK_NOFOLLOW | AT_EMPTY_PATH) != 0 {
        return Err(AxError::InvalidInput);
    }

    let mut path_buf = UserPathBuf::new();
    let path = path_buf.load(path)?;
    #[cfg(debug_assertions)]
    debug!("sys_faccessat2 <= dirfd: {dirfd}, path: {path:?}, mode: {mode}, flags: {flags}");

    if mode & !(R_OK | W_OK | X_OK) != 0 {
        return Err(AxError::InvalidInput);
    }

    let proc_data = current().as_thread().proc_data.clone();
    let credentials = proc_data.credentials();
    let (uid, gid) = if flags & AT_EACCESS != 0 {
        (credentials.effective_uid, credentials.effective_gid)
    } else {
        (credentials.real_uid, credentials.real_gid)
    };
    let groups = proc_data.supplementary_groups();
    let mut check_search =
        |directory: &Location| check_directory_search(directory, uid, gid, &groups);
    let file = resolve_at_with_check(dirfd, path, flags, &mut check_search)?;
    if mode & W_OK != 0
        && let Some(loc) = file.location()
        && loc.is_read_only()
        && !matches!(
            loc.node_type(),
            NodeType::Fifo | NodeType::CharacterDevice | NodeType::BlockDevice | NodeType::Socket
        )
    {
        return Err(AxError::ReadOnlyFilesystem);
    }
    let stat = file.stat()?;
    check_access_mode(
        stat.mode as u16,
        stat.uid,
        stat.gid,
        uid,
        gid,
        &groups,
        mode,
    )?;
    Ok(0)
}

pub(crate) fn check_directory_search(
    directory: &Location,
    uid: u32,
    gid: u32,
    groups: &[u32],
) -> AxResult<()> {
    if uid == 0 {
        return Ok(());
    }
    let metadata = directory.metadata()?;
    check_access_mode(
        metadata.mode.bits(),
        metadata.uid,
        metadata.gid,
        uid,
        gid,
        groups,
        X_OK,
    )
}

pub(crate) fn check_access_mode(
    mode: u16,
    owner_uid: u32,
    owner_gid: u32,
    uid: u32,
    gid: u32,
    supplementary_groups: &[u32],
    requested: u32,
) -> AxResult<()> {
    if uid == 0 {
        if requested & X_OK != 0 && mode & 0o111 == 0 {
            return Err(AxError::PermissionDenied);
        }
        return Ok(());
    }

    let allowed = if uid == owner_uid {
        (mode >> 6) & 0o7
    } else if gid == owner_gid || supplementary_groups.contains(&owner_gid) {
        (mode >> 3) & 0o7
    } else {
        mode & 0o7
    };
    if requested & !(allowed as u32) != 0 {
        return Err(AxError::PermissionDenied);
    }
    Ok(())
}

fn statfs(loc: &Location) -> AxResult<statfs> {
    let stat = loc.filesystem().stat()?;
    // FIXME: Zeroable
    let mut result: statfs = unsafe { core::mem::zeroed() };
    result.f_type = stat.fs_type as _;
    result.f_bsize = stat.block_size as _;
    result.f_blocks = stat.blocks as _;
    result.f_bfree = stat.blocks_free as _;
    result.f_bavail = stat.blocks_available as _;
    result.f_files = stat.file_count as _;
    result.f_ffree = stat.free_file_count as _;
    // TODO: fsid
    result.f_fsid = __kernel_fsid_t {
        val: [0, loc.mountpoint().device() as _],
    };
    result.f_namelen = stat.name_length as _;
    result.f_frsize = stat.fragment_size as _;
    result.f_flags = stat.mount_flags as _;
    if loc.is_read_only() {
        result.f_flags |= MS_RDONLY as i64;
    }
    Ok(result)
}

pub fn sys_statfs(path: *const c_char, buf: *mut statfs) -> AxResult<isize> {
    let path = vm_load_string(path)?;
    debug!("sys_statfs <= path: {path:?}");

    let task = current();
    let proc_data = &task.as_thread().proc_data;
    let credentials = proc_data.credentials();
    let uid = credentials.effective_uid;
    let groups = (uid != 0).then(|| proc_data.supplementary_groups());
    let loc = FS_CONTEXT.lock().resolve_with_check(path, &mut |dir| {
        check_directory_search(
            dir,
            uid,
            credentials.effective_gid,
            groups.as_deref().unwrap_or_default(),
        )
    })?;
    buf.vm_write(statfs(&loc)?)?;
    Ok(0)
}

pub fn sys_fstatfs(fd: i32, buf: *mut statfs) -> AxResult<isize> {
    debug!("sys_fstatfs <= fd: {fd}");

    let file = get_file_like(fd)?;
    let result = if let Some(file) = file.downcast_ref::<File>() {
        statfs(file.inner().location())?
    } else if let Some(dir) = file.downcast_ref::<Directory>() {
        statfs(dir.inner())?
    } else if file.is::<Pipe>() {
        let mut result: statfs = unsafe { core::mem::zeroed() };
        result.f_type = PIPEFS_MAGIC as _;
        result.f_bsize = PAGE_SIZE_4K as _;
        result.f_frsize = PAGE_SIZE_4K as _;
        result.f_namelen = MAX_NAME_LEN as _;
        result
    } else {
        return Err(AxError::InvalidInput);
    };
    buf.vm_write(result)?;
    Ok(0)
}
