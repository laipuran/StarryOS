// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{format, string::ToString, sync::Arc, vec};
use core::{
    ffi::{c_char, c_int},
    mem::{self, MaybeUninit},
};

use axerrno::{AxError, AxResult, LinuxError};
use axfs::{FS_CONTEXT, FileBackend, FileFlags, OpenOptions, OpenResult};
use axfs_ng_vfs::{
    DirEntry, FileNode, Location, MetadataUpdate, NodePermission, NodeType, Reference,
};
use axtask::current;
use bitflags::bitflags;
use linux_raw_sys::general::*;
use starry_vm::{VmMutPtr, VmPtr, vm_read_slice};

use super::stat::UserPathBuf;
use crate::{
    file::{
        Directory, File, FileLike, Pipe, add_file_like, clear_current_fd_cache, close_file_like,
        current_fd_table, get_file_like, lease::Lease, locks, with_fs_at,
    },
    pseudofs::{Device, dev::tty},
    task::AsThread,
};

/// Convert open flags to [`OpenOptions`].
fn flags_to_options(flags: c_int, mode: __kernel_mode_t, (uid, gid): (u32, u32)) -> OpenOptions {
    let flags = flags as u32;
    let mut options = OpenOptions::new();
    options.mode(mode).user(uid, gid);
    match flags & 0b11 {
        O_RDONLY => options.read(true),
        O_WRONLY => options.write(true),
        _ => options.read(true).write(true),
    };
    if flags & O_APPEND != 0 && flags & O_ACCMODE != O_RDONLY {
        options.append(true);
    }
    if flags & O_TRUNC != 0 {
        options.truncate(true);
    }
    if flags & O_CREAT != 0 {
        options.create(true);
    }
    if flags & O_PATH != 0 {
        options.path(true);
    }
    if flags & O_EXCL != 0 {
        options.create_new(true);
    }
    if flags & O_DIRECTORY != 0 {
        options.directory(true);
    }
    if flags & O_NOFOLLOW != 0 {
        options.no_follow(true);
    }
    if flags & O_DIRECT != 0 {
        options.direct(true);
    }
    options
}

fn check_open_permissions(
    metadata: &axfs_ng_vfs::Metadata,
    uid: u32,
    gid: u32,
    read: bool,
    write: bool,
) -> AxResult {
    if uid == 0 {
        return Ok(());
    }

    let required = if uid == metadata.uid {
        [NodePermission::OWNER_READ, NodePermission::OWNER_WRITE]
    } else if gid == metadata.gid {
        [NodePermission::GROUP_READ, NodePermission::GROUP_WRITE]
    } else {
        [NodePermission::OTHER_READ, NodePermission::OTHER_WRITE]
    };
    if (read && !metadata.mode.contains(required[0]))
        || (write && !metadata.mode.contains(required[1]))
    {
        return Err(AxError::PermissionDenied);
    }
    Ok(())
}

fn check_create_file_parent(parent: &Location, uid: u32, gid: u32) -> AxResult {
    if uid == 0 {
        return Ok(());
    }
    let metadata = parent.metadata()?;

    let required = if uid == metadata.uid {
        [NodePermission::OWNER_WRITE, NodePermission::OWNER_EXEC]
    } else if gid == metadata.gid {
        [NodePermission::GROUP_WRITE, NodePermission::GROUP_EXEC]
    } else {
        [NodePermission::OTHER_WRITE, NodePermission::OTHER_EXEC]
    };
    if !metadata.mode.contains(required[0]) || !metadata.mode.contains(required[1]) {
        return Err(AxError::PermissionDenied);
    }
    Ok(())
}

fn add_to_fd(result: OpenResult, flags: u32, truncate: bool) -> AxResult<i32> {
    let f: Arc<dyn FileLike> = match result {
        OpenResult::File(mut file) => {
            // /dev/xx handling
            if matches!(
                file.location().node_type(),
                NodeType::CharacterDevice | NodeType::BlockDevice
            ) && let Ok(device) = file.location().entry().downcast::<Device>()
            {
                let inner = device.inner().as_any();
                if let Some(ptmx) = inner.downcast_ref::<tty::Ptmx>() {
                    // Opening /dev/ptmx creates a new pseudo-terminal
                    let (master, pty_number) = ptmx.create_pty()?;
                    // TODO: this is cursed
                    let pts = FS_CONTEXT.lock().resolve("/dev/pts")?;
                    let entry = DirEntry::new_file(
                        FileNode::new(master),
                        NodeType::CharacterDevice,
                        Reference::new(Some(pts.entry().clone()), pty_number.to_string()),
                    );
                    let loc = Location::new(file.location().mountpoint().clone(), entry);
                    file = axfs::File::new(FileBackend::Direct(loc), file.flags());
                } else if inner.is::<tty::CurrentTty>() {
                    let term = current()
                        .as_thread()
                        .proc_data
                        .proc
                        .group()
                        .session()
                        .terminal()
                        .ok_or(AxError::NotFound)?;
                    let path = if term.is::<tty::NTtyDriver>() {
                        "/dev/console".to_string()
                    } else if let Some(pts) = term.downcast_ref::<tty::PtyDriver>() {
                        format!("/dev/pts/{}", pts.pty_number())
                    } else {
                        panic!("unknown terminal type")
                    };
                    let loc = FS_CONTEXT.lock().resolve(&path)?;
                    file = axfs::File::new(FileBackend::Direct(loc), file.flags());
                }
            }
            // OpenOptions::append also grants write access. O_RDONLY must
            // retain the status bit without gaining that permission.
            if flags & (O_ACCMODE | O_APPEND | O_PATH) == O_APPEND {
                file.set_append(true);
            }
            let lease = if file.is_path() {
                None
            } else {
                Lease::open(
                    file.location(),
                    file.flags().contains(FileFlags::WRITE),
                    truncate,
                    flags & O_NONBLOCK != 0,
                )?
            };
            if truncate {
                file.backend()?.set_len(0)?;
                if flags & O_APPEND != 0 {
                    axio::Seek::seek(&mut &file, axio::SeekFrom::Start(0))?;
                }
            }
            Arc::new(File::new_opened(file, flags & O_NOATIME != 0, lease))
        }
        OpenResult::Dir(dir) => Arc::new(Directory::new(dir, flags & O_PATH != 0)),
    };
    if flags & O_NONBLOCK != 0 {
        f.set_nonblocking(true)?;
    }
    add_file_like(f, flags & O_CLOEXEC != 0)
}

/// Open or create a file.
/// fd: file descriptor
/// filename: file path to be opened or created
/// flags: open flags
/// mode: see man 7 inode
/// return new file descriptor if succeed, or return -1.
pub fn sys_openat(
    dirfd: c_int,
    path: *const c_char,
    flags: i32,
    mode: __kernel_mode_t,
) -> AxResult<isize> {
    let mut path_buf = UserPathBuf::new();
    let path = path_buf.load(path)?.ok_or(AxError::BadAddress)?;
    #[cfg(debug_assertions)]
    debug!("sys_openat <= {dirfd} {path:?} {flags:#o} {mode:#o}");

    let mode = mode & !current().as_thread().proc_data.umask();

    let credentials = current().as_thread().proc_data.credentials();
    let uid = credentials.fsuid;
    let fsgid = credentials.fsgid;
    let gid = fsgid;
    let mut truncate = false;
    let fast_existing = flags as u32 & (O_CREAT | O_PATH | O_NOFOLLOW) == 0;
    with_fs_at(dirfd, path, |fs| {
        if fast_existing {
            let loc = fs.resolve(path)?;
            let access_mode = flags as u32 & O_ACCMODE;
            if loc.is_read_only()
                && (access_mode != O_RDONLY || flags as u32 & O_TRUNC != 0)
                && !matches!(
                    loc.node_type(),
                    NodeType::Fifo
                        | NodeType::CharacterDevice
                        | NodeType::BlockDevice
                        | NodeType::Socket
                )
            {
                return Err(AxError::ReadOnlyFilesystem);
            }
            if uid != 0 {
                check_open_permissions(
                    &loc.metadata()?,
                    uid,
                    fsgid,
                    access_mode != O_WRONLY,
                    access_mode != O_RDONLY || flags as u32 & O_TRUNC != 0,
                )?;
            }
            let mut options = flags_to_options(flags, mode, (uid, gid));
            // Never sleep for a lease while holding FS_CONTEXT, or truncate
            // the inode before its holder has relinquished the lease.
            if flags as u32 & O_TRUNC != 0 && loc.node_type() == NodeType::RegularFile {
                truncate = true;
                options.truncate(false);
            }
            return options.open_loc(loc);
        }
        // Root bypasses file permission checks, and opening a new or existing
        // entry with O_CREAT can be done directly through the parent dentry
        // cache or create operation instead of resolving the final name first.
        let fast_create_flags = flags as u32
            & (O_CREAT | O_PATH | O_NOFOLLOW | O_TMPFILE | O_ACCMODE)
            == O_CREAT | O_WRONLY;
        let fast_create_flags_rw = flags as u32
            & (O_CREAT | O_PATH | O_NOFOLLOW | O_TMPFILE | O_ACCMODE)
            == O_CREAT | O_RDWR;
        if uid == 0 && (fast_create_flags || fast_create_flags_rw) {
            let (parent, name) = fs.resolve_parent_cached(axfs_ng_vfs::path::Path::new(path))?;
            if name != "." && name != ".." {
                let metadata = parent.metadata()?;
                let gid = if metadata.mode.contains(NodePermission::SET_GID) {
                    metadata.gid
                } else {
                    gid
                };
                let permission = NodePermission::from_bits_truncate(mode as _);
                let create_new = flags as u32 & O_EXCL != 0;
                let (mut loc, created) =
                    match parent.create(&name, NodeType::RegularFile, permission) {
                        Ok(loc) => {
                            if gid != 0 {
                                loc.update_metadata(MetadataUpdate {
                                    owner: Some((uid, gid)),
                                    ..Default::default()
                                })?;
                            }
                            (loc, true)
                        }
                        Err(error) => {
                            let existing = parent
                                .lookup_cached_no_follow(&name)
                                .map_or_else(|| parent.lookup_no_follow(&name), Ok);
                            match existing {
                                Ok(entry) => {
                                    if create_new {
                                        return Err(AxError::AlreadyExists);
                                    }
                                    (entry, false)
                                }
                                Err(_) => return Err(error),
                            }
                        }
                    };
                if loc.node_type() == NodeType::Symlink {
                    loc = fs
                        .with_current_dir(parent.clone())?
                        .try_resolve_symlink(loc, &mut 0)?;
                }
                let access_mode = flags as u32 & O_ACCMODE;
                if loc.is_read_only()
                    && (access_mode != O_RDONLY || flags as u32 & O_TRUNC != 0)
                    && !matches!(
                        loc.node_type(),
                        NodeType::Fifo
                            | NodeType::CharacterDevice
                            | NodeType::BlockDevice
                            | NodeType::Socket
                    )
                {
                    return Err(AxError::ReadOnlyFilesystem);
                }
                let mut options = flags_to_options(flags, mode, (uid, gid));
                if flags as u32 & O_TRUNC != 0
                    && loc.node_type() == NodeType::RegularFile
                    && loc.len().unwrap_or(1) != 0
                {
                    // Truncate after acquiring the open file description lease,
                    // as in the regular slow path.
                    options.truncate(false);
                    truncate = true;
                }
                let _ = created;
                return options.open_loc(loc);
            }
        }
        let parent_and_name = if flags as u32 & O_CREAT != 0 {
            Some(fs.resolve_parent(axfs_ng_vfs::path::Path::new(path))?)
        } else {
            None
        };
        let existing = if let Some((parent, name)) = &parent_and_name {
            match fs.resolve_child(parent, name) {
                Ok(existing) => Some(existing),
                Err(AxError::NotFound) => None,
                Err(error) => return Err(error),
            }
        } else {
            None
        };
        let gid = if let Some((parent, _)) = &parent_and_name {
            let metadata = parent.metadata()?;
            if existing.is_none() {
                check_create_file_parent(parent, uid, gid)?;
            }
            if metadata.mode.contains(NodePermission::SET_GID) {
                metadata.gid
            } else {
                gid
            }
        } else {
            gid
        };
        let effective_flags = if existing.is_some() {
            flags & !(O_CREAT as c_int)
        } else {
            flags
        };
        let mut options = flags_to_options(effective_flags, mode, (uid, gid));
        if flags as u32 & O_NOFOLLOW != 0
            && flags as u32 & O_PATH == 0
            && let Ok(loc) = fs.resolve_no_follow(path)
            && loc.metadata()?.node_type == NodeType::Symlink
        {
            return Err(AxError::FilesystemLoop);
        }
        if flags as u32 & O_PATH == 0
            && let Some(loc) = existing.or_else(|| match &parent_and_name {
                Some((parent, name)) => fs.resolve_child(parent, name).ok(),
                None => fs.resolve(path).ok(),
            })
        {
            let access_mode = flags as u32 & O_ACCMODE;
            if loc.is_read_only()
                && (access_mode != O_RDONLY || flags as u32 & O_TRUNC != 0)
                && !matches!(
                    loc.node_type(),
                    NodeType::Fifo
                        | NodeType::CharacterDevice
                        | NodeType::BlockDevice
                        | NodeType::Socket
                )
            {
                return Err(AxError::ReadOnlyFilesystem);
            }
            check_open_permissions(
                &loc.metadata()?,
                uid,
                fsgid,
                access_mode != O_WRONLY,
                access_mode != O_RDONLY || flags as u32 & O_TRUNC != 0,
            )?;
            // Never sleep for a lease while holding FS_CONTEXT, or truncate
            // the inode before its holder has relinquished the lease.
            if flags as u32 & O_TRUNC != 0 && loc.node_type() == NodeType::RegularFile {
                truncate = true;
                options.truncate(false);
            }
        }
        let open_with = |opts: &OpenOptions| match &parent_and_name {
            Some((parent, name)) => opts.open_in(fs, parent, name),
            None => opts.open(fs, path),
        };
        if flags as u32 & O_CREAT != 0
            && flags as u32 & O_ACCMODE == O_RDONLY
            && effective_flags as u32 & O_CREAT != 0
        {
            // axfs-ng disallows read-only creation. Create with write access,
            // then reopen read-only so the returned descriptor has Linux
            // O_RDONLY semantics.
            open_with(&flags_to_options(
                effective_flags | O_WRONLY as c_int,
                mode,
                (uid, gid),
            ))?;
            let read_flags =
                effective_flags & !(O_CREAT as c_int | O_EXCL as c_int | O_TRUNC as c_int);
            open_with(&flags_to_options(read_flags, mode, (uid, gid)))
        } else {
            open_with(&options)
        }
    })
    .and_then(|it| add_to_fd(it, flags as _, truncate))
    .map(|fd| fd as isize)
}

pub fn sys_openat2(
    dirfd: c_int,
    path: *const c_char,
    how: *const open_how,
    size: usize,
) -> AxResult<isize> {
    let how_size = mem::size_of::<open_how>();
    if size < how_size {
        return Err(AxError::InvalidInput);
    }

    let how_ptr = how;
    let how = unsafe { how.vm_read_uninit()?.assume_init() };
    if size > how_size {
        let extra_size = size - how_size;
        if extra_size > 4096 {
            return Err(AxError::from(LinuxError::E2BIG));
        }
        let mut extra = vec![MaybeUninit::<u8>::uninit(); extra_size];
        vm_read_slice(how_ptr.cast::<u8>().wrapping_add(how_size), &mut extra)?;
        if extra
            .iter()
            .any(|byte| unsafe { byte.assume_init_read() != 0 })
        {
            return Err(AxError::from(LinuxError::E2BIG));
        }
    }

    let mut path_buf = UserPathBuf::new();
    let path_string = path_buf.load(path)?.ok_or(AxError::BadAddress)?;
    const RESOLVE_NO_XDEV: u64 = 0x01;
    const RESOLVE_NO_MAGICLINKS: u64 = 0x02;
    const RESOLVE_NO_SYMLINKS: u64 = 0x04;
    const RESOLVE_BENEATH: u64 = 0x08;
    const RESOLVE_IN_ROOT: u64 = 0x10;
    const RESOLVE_VALID: u64 = RESOLVE_NO_XDEV
        | RESOLVE_NO_MAGICLINKS
        | RESOLVE_NO_SYMLINKS
        | RESOLVE_BENEATH
        | RESOLVE_IN_ROOT;
    const OPEN_FLAGS_VALID: u32 = O_ACCMODE
        | O_APPEND
        | O_CREAT
        | O_EXCL
        | O_NOCTTY
        | O_TRUNC
        | O_NONBLOCK
        | O_DSYNC
        | FASYNC
        | O_DIRECT
        | O_LARGEFILE
        | O_DIRECTORY
        | O_NOFOLLOW
        | O_NOATIME
        | O_CLOEXEC
        | O_SYNC
        | O_PATH
        | O_TMPFILE;

    if how.flags > u32::MAX as u64
        || how.flags as u32 & !OPEN_FLAGS_VALID != 0
        || how.mode > 0o7777
        || (how.mode != 0 && how.flags as u32 & (O_CREAT | O_TMPFILE) == 0)
        || how.resolve & !RESOLVE_VALID != 0
        || how.resolve & RESOLVE_BENEATH != 0 && how.resolve & RESOLVE_IN_ROOT != 0
    {
        return Err(AxError::InvalidInput);
    }

    if how.resolve & RESOLVE_BENEATH != 0
        && (path_string.starts_with('/') || path_string.split('/').any(|part| part == ".."))
    {
        return Err(AxError::from(LinuxError::EXDEV));
    }
    if how.resolve & RESOLVE_IN_ROOT != 0 && path_string.starts_with('/') {
        return Err(AxError::NotFound);
    }

    if how.resolve & (RESOLVE_NO_XDEV | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_SYMLINKS) != 0 {
        with_fs_at(dirfd, path_string, |fs| {
            if how.resolve & RESOLVE_NO_XDEV != 0 {
                let start_device = fs.current_dir().metadata()?.device;
                let target = match fs.resolve(path_string) {
                    Ok(target) => target,
                    Err(AxError::NotFound) => {
                        fs.resolve_parent(axfs_ng_vfs::path::Path::new(path_string))?
                            .0
                    }
                    Err(error) => return Err(error),
                };
                if target.metadata()?.device != start_device {
                    return Err(AxError::from(LinuxError::EXDEV));
                }
            }

            if how.resolve & RESOLVE_NO_SYMLINKS != 0
                && fs
                    .resolve_no_follow(path_string)
                    .is_ok_and(|target| target.node_type() == NodeType::Symlink)
            {
                return Err(AxError::FilesystemLoop);
            }

            if how.resolve & RESOLVE_NO_MAGICLINKS != 0
                && path_string.starts_with("/proc/")
                && fs
                    .resolve_no_follow(path_string)
                    .is_ok_and(|target| target.node_type() == NodeType::Symlink)
            {
                return Err(AxError::FilesystemLoop);
            }
            Ok(())
        })?;
    }

    sys_openat(dirfd, path, how.flags as c_int, how.mode as __kernel_mode_t)
}

/// Open a file by `filename` and insert it into the file descriptor table.
///
/// Return its index in the file table (`fd`). Return `EMFILE` if it already
/// has the maximum number of files open.
#[cfg(target_arch = "x86_64")]
pub fn sys_open(path: *const c_char, flags: i32, mode: __kernel_mode_t) -> AxResult<isize> {
    sys_openat(AT_FDCWD as _, path, flags, mode)
}

pub fn sys_close(fd: c_int) -> AxResult<isize> {
    #[cfg(debug_assertions)]
    debug!("sys_close <= {fd}");
    close_file_like(fd)?;
    Ok(0)
}

bitflags! {
    #[derive(Debug, Clone, Copy)]
    struct CloseRangeFlags: u32 {
        const UNSHARE = 1 << 1;
        const CLOEXEC = 1 << 2;
    }
}

pub fn sys_close_range(first: u32, last: u32, flags: u32) -> AxResult<isize> {
    if last < first {
        return Err(AxError::InvalidInput);
    }
    let flags = CloseRangeFlags::from_bits(flags).ok_or(AxError::InvalidInput)?;
    #[cfg(debug_assertions)]
    debug!("sys_close_range <= fds: [{first}, {last}], flags: {flags:?}");
    clear_current_fd_cache();
    let files = if flags.contains(CloseRangeFlags::UNSHARE) {
        current().as_thread().unshare_fd_table()
    } else {
        current_fd_table()
    };

    let cloexec = flags.contains(CloseRangeFlags::CLOEXEC);
    let mut fd_table = files.write();
    if let Some(max_index) = fd_table.ids().next_back() {
        for fd in first as usize..=(last as usize).min(max_index) {
            if cloexec {
                if let Some(f) = fd_table.get_mut(fd) {
                    f.cloexec = true;
                }
            } else if let Some(file) = fd_table.remove(fd) {
                file.close();
            }
        }
    }

    Ok(0)
}

fn fcntl_dupfd(old_fd: c_int, min_fd: u32, cloexec: bool) -> AxResult<isize> {
    let limit = current().as_thread().proc_data.rlim.read()[RLIMIT_NOFILE].current;
    let files = current_fd_table();
    let mut table = files.write();
    let file = table
        .get(old_fd as usize)
        .ok_or(AxError::BadFileDescriptor)?;
    if u64::from(min_fd) >= limit {
        return Err(AxError::InvalidInput);
    }
    let end = limit.min(table.capacity() as u64) as usize;
    let new_fd = (min_fd as usize..end)
        .find(|&fd| !table.is_assigned(fd))
        .ok_or(AxError::TooManyOpenFiles)?;
    let mut file = file.clone();
    file.cloexec = cloexec;
    Ok(table
        .add_at(new_fd, file)
        .map_err(|_| AxError::TooManyOpenFiles)? as _)
}

pub fn sys_dup(old_fd: c_int) -> AxResult<isize> {
    debug!("sys_dup <= {old_fd}");
    Ok(add_file_like(get_file_like(old_fd)?, false)? as _)
}

#[cfg(target_arch = "x86_64")]
pub fn sys_dup2(old_fd: c_int, new_fd: c_int) -> AxResult<isize> {
    if old_fd == new_fd {
        get_file_like(new_fd)?;
        return Ok(new_fd as _);
    }
    sys_dup3(old_fd, new_fd, 0)
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Dup3Flags: c_int {
        const O_CLOEXEC = O_CLOEXEC as _; // Close on exec
    }
}

pub fn sys_dup3(old_fd: c_int, new_fd: c_int, flags: c_int) -> AxResult<isize> {
    let flags = Dup3Flags::from_bits(flags).ok_or(AxError::InvalidInput)?;
    debug!("sys_dup3 <= old_fd: {old_fd}, new_fd: {new_fd}, flags: {flags:?}");

    if old_fd == new_fd {
        return Err(AxError::InvalidInput);
    }

    clear_current_fd_cache();
    let files = current_fd_table();
    let mut fd_table = files.write();
    let mut f = fd_table
        .get(old_fd as _)
        .cloned()
        .ok_or(AxError::BadFileDescriptor)?;
    f.cloexec = flags.contains(Dup3Flags::O_CLOEXEC);

    if let Some(replaced) = fd_table.remove(new_fd as _) {
        replaced.close();
    }
    fd_table
        .add_at(new_fd as _, f)
        .map_err(|_| AxError::BadFileDescriptor)?;

    Ok(new_fd as _)
}

pub fn sys_fcntl(fd: c_int, cmd: c_int, arg: usize) -> AxResult<isize> {
    debug!("sys_fcntl <= fd: {fd} cmd: {cmd} arg: {arg}");

    match cmd as u32 {
        F_DUPFD | F_DUPFD_CLOEXEC => fcntl_dupfd(fd, arg as u32, cmd as u32 == F_DUPFD_CLOEXEC),
        F_SETLK | F_SETLKW | F_GETLK | F_OFD_SETLK | F_OFD_SETLKW | F_OFD_GETLK => {
            let file = get_file_like(fd)?;
            let arg = arg as *mut flock64;
            // SAFETY: flock64 contains only integers. SETLK accepts read-only input.
            let mut lock = unsafe { arg.vm_read_uninit()?.assume_init() };
            locks::fcntl_record_lock(
                file.as_ref(),
                current().as_thread().proc_data.proc.pid(),
                cmd as u32,
                &mut lock,
            )?;
            if matches!(cmd as u32, F_GETLK | F_OFD_GETLK) {
                arg.vm_write(lock)?;
            }
            Ok(0)
        }
        F_SETOWN | F_GETOWN | F_SETOWN_EX | F_GETOWN_EX | F_SETSIG | F_GETSIG => {
            let file = get_file_like(fd)?;
            if file.is_path_only() {
                return Err(AxError::BadFileDescriptor);
            }
            let signals = if let Some(pipe) = file.downcast_ref::<Pipe>() {
                pipe.signals()
            } else if let Some(file) = file.downcast_ref::<File>() {
                &file.io_signals
            } else {
                return Err(AxError::InvalidInput);
            };
            signals.fcntl(cmd as u32, arg)
        }
        F_SETFL => {
            let f = get_file_like(fd)?;
            if f.is_path_only() {
                return Err(AxError::BadFileDescriptor);
            }
            f.set_nonblocking(arg as u32 & O_NONBLOCK != 0)?;
            if let Some(file) = f.downcast_ref::<File>() {
                file.inner().set_append(arg as u32 & O_APPEND != 0);
            } else if let Some(pipe) = f.downcast_ref::<Pipe>() {
                pipe.signals()
                    .enable((arg as u32 & FASYNC != 0).then_some(fd));
            }
            Ok(0)
        }
        F_GETFL => {
            let f = get_file_like(fd)?;

            if f.is_path_only() {
                return Ok(O_PATH as _);
            }
            let mut ret = if f.nonblocking() { O_NONBLOCK } else { 0 };
            if let Some(file) = f.downcast_ref::<File>() {
                let flags = file.inner().flags();
                if flags.contains(FileFlags::WRITE) {
                    ret |= if flags.contains(FileFlags::READ) {
                        O_RDWR
                    } else {
                        O_WRONLY
                    };
                }
                if flags.contains(FileFlags::APPEND) {
                    ret |= O_APPEND;
                }
            } else if let Some(pipe) = f.downcast_ref::<Pipe>() {
                if pipe.is_write() {
                    ret |= O_WRONLY;
                }
                if pipe.signals().enabled() {
                    ret |= FASYNC;
                }
            } else if !f.is::<Directory>() {
                ret |= O_RDWR;
            }
            Ok(ret as _)
        }
        F_GETFD => {
            let cloexec = current_fd_table()
                .read()
                .get(fd as _)
                .ok_or(AxError::BadFileDescriptor)?
                .cloexec;
            Ok(if cloexec { FD_CLOEXEC as _ } else { 0 })
        }
        F_SETFD => {
            let cloexec = arg & FD_CLOEXEC as usize != 0;
            current_fd_table()
                .write()
                .get_mut(fd as _)
                .ok_or(AxError::BadFileDescriptor)?
                .cloexec = cloexec;
            Ok(0)
        }
        F_GETLEASE | F_SETLEASE => {
            let file = get_file_like(fd)?
                .downcast_arc::<File>()
                .map_err(|_| AxError::InvalidInput)?;
            let lease = file.lease.as_ref().ok_or(AxError::InvalidInput)?;
            if cmd as u32 == F_GETLEASE {
                return Ok(lease.get(&file) as _);
            }
            let task = current();
            let process = &task.as_thread().proc_data;
            if process.capabilities().effective[0] & (1 << CAP_LEASE) == 0
                && process.credentials().effective_uid != file.inner().location().metadata()?.uid
            {
                return Err(AxError::PermissionDenied);
            }
            lease.set(&file, fd, arg as u32)?;
            Ok(0)
        }
        F_GETPIPE_SZ => {
            let pipe = Pipe::from_fd(fd)?;
            Ok(pipe.capacity() as _)
        }
        F_SETPIPE_SZ => {
            let pipe = Pipe::from_fd(fd)?;
            pipe.resize(arg)?;
            Ok(0)
        }
        _ => {
            get_file_like(fd)?;
            Err(AxError::InvalidInput)
        }
    }
}

pub fn sys_flock(fd: c_int, operation: c_int) -> AxResult<isize> {
    debug!("flock <= fd: {fd}, operation: {operation}");
    crate::file::flock::flock(fd, operation as u32)?;
    Ok(0)
}
