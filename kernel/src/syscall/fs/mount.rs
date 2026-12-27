// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::borrow::Cow;
use core::{
    ffi::{c_char, c_void},
    sync::atomic::{AtomicUsize, Ordering},
    task::Context,
};

use axerrno::{AxError, AxResult};
use axfs::FS_CONTEXT;
use axfs_ng_vfs::MountPropagation;
use axpoll::{IoEvents, Pollable};
use linux_raw_sys::general::{
    AT_EMPTY_PATH, AT_FDCWD, AT_NO_AUTOMOUNT, AT_RECURSIVE, AT_SYMLINK_NOFOLLOW, FSOPEN_CLOEXEC,
    FSPICK_CLOEXEC, FSPICK_EMPTY_PATH, FSPICK_NO_AUTOMOUNT, FSPICK_SYMLINK_NOFOLLOW, MS_BIND,
    MS_MOVE, MS_PRIVATE, MS_RDONLY, MS_REC, MS_REMOUNT, MS_SHARED, MS_SILENT, MS_SLAVE,
    MS_UNBINDABLE, OPEN_TREE_CLOEXEC, OPEN_TREE_CLONE,
};
use memory_addr::PAGE_SIZE_4K;
use starry_vm::VmPtr;
use syscalls::Sysno;

use super::io::{add_dummy_fd, should_fallback_to_qemu};
use crate::{
    file::{FileLike, get_file_like, resolve_at},
    mm::vm_load_string,
    pseudofs::MemoryFs,
};

/// Filesystem types accepted by the placeholder `fsopen` implementation.
fn supported_fs_type(name: &str) -> bool {
    matches!(name, "tmpfs" | "vfat" | "ext2" | "ext3" | "ext4")
}

struct FsContextFd {
    legacy_data_size: AtomicUsize,
}

impl FileLike for FsContextFd {
    fn path(&self) -> Cow<'_, str> {
        "anon_inode:[fscontext]".into()
    }
}

impl Pollable for FsContextFd {
    fn poll(&self) -> IoEvents {
        IoEvents::empty()
    }

    fn register(&self, _context: &mut Context<'_>, _events: IoEvents) {}
}

fn add_fs_context_fd(sysno: Sysno, cloexec: bool) -> AxResult<isize> {
    if should_fallback_to_qemu() {
        return Err(AxError::Unsupported);
    }
    debug!("Placeholder fscontext fd created: {sysno}");
    FsContextFd {
        legacy_data_size: AtomicUsize::new(0),
    }
    .add_to_fd_table(cloexec)
    .map(|fd| fd as isize)
}

pub fn sys_fsopen(fs_name: *const c_char, flags: u32) -> AxResult<isize> {
    debug!("sys_fsopen <= fs_name: {fs_name:p}, flags: {flags:#x}");
    if flags & !FSOPEN_CLOEXEC != 0 {
        return Err(AxError::InvalidInput);
    }
    let fs_name = vm_load_string(fs_name)?;
    if !supported_fs_type(&fs_name) {
        return Err(AxError::NoSuchDevice);
    }
    add_fs_context_fd(Sysno::fsopen, flags & FSOPEN_CLOEXEC != 0)
}

pub fn sys_fspick(dirfd: i32, path: *const c_char, flags: u32) -> AxResult<isize> {
    debug!("sys_fspick <= dirfd: {dirfd}, path: {path:p}, flags: {flags:#x}");
    const FSPICK_ALLOWED: u32 =
        FSPICK_CLOEXEC | FSPICK_SYMLINK_NOFOLLOW | FSPICK_NO_AUTOMOUNT | FSPICK_EMPTY_PATH;
    if flags & !FSPICK_ALLOWED != 0 {
        return Err(AxError::InvalidInput);
    }
    let path = vm_load_string(path)?;
    let mut lookup_flags = 0;
    if flags & FSPICK_SYMLINK_NOFOLLOW != 0 {
        lookup_flags |= AT_SYMLINK_NOFOLLOW;
    }
    if flags & FSPICK_EMPTY_PATH != 0 {
        lookup_flags |= AT_EMPTY_PATH;
    }
    let resolved = resolve_at(dirfd, Some(&path), lookup_flags)?;
    let Some(location) = resolved.location() else {
        return Err(AxError::InvalidInput);
    };
    if !location.is_root_of_mount() {
        return Err(AxError::InvalidInput);
    }
    add_fs_context_fd(Sysno::fspick, flags & FSPICK_CLOEXEC != 0)
}

pub fn sys_open_tree(dirfd: i32, path: *const c_char, flags: u32) -> AxResult<isize> {
    debug!("sys_open_tree <= dirfd: {dirfd}, path: {path:p}, flags: {flags:#x}");
    const OPEN_TREE_ALLOWED: u32 = OPEN_TREE_CLONE
        | OPEN_TREE_CLOEXEC
        | AT_NO_AUTOMOUNT
        | AT_SYMLINK_NOFOLLOW
        | AT_EMPTY_PATH
        | AT_RECURSIVE;
    if flags & !OPEN_TREE_ALLOWED != 0 {
        return Err(AxError::InvalidInput);
    }
    if flags & AT_RECURSIVE != 0 && flags & OPEN_TREE_CLONE == 0 {
        return Err(AxError::InvalidInput);
    }
    let path = vm_load_string(path)?;
    let mut lookup_flags = 0;
    if flags & AT_SYMLINK_NOFOLLOW != 0 {
        lookup_flags |= AT_SYMLINK_NOFOLLOW;
    }
    if flags & AT_EMPTY_PATH != 0 {
        lookup_flags |= AT_EMPTY_PATH;
    }
    resolve_at(dirfd, Some(&path), lookup_flags)?;
    add_dummy_fd(Sysno::open_tree, flags & OPEN_TREE_CLOEXEC != 0, false)
}

fn is_common_mount_flag(key: &str) -> bool {
    matches!(
        key,
        "dirsync" | "lazytime" | "mand" | "ro" | "sync" | "async" | "nolazytime" | "nomand" | "rw"
    )
}

fn legacy_add_option(
    context: &FsContextFd,
    key_len: usize,
    value_len: Option<usize>,
) -> AxResult<()> {
    let len = key_len + value_len.map_or(0, |len| 1 + len);
    let size = context.legacy_data_size.load(Ordering::Acquire);
    if len
        .checked_add(size)
        .and_then(|total| total.checked_add(2))
        .is_none_or(|total| total > PAGE_SIZE_4K)
    {
        return Err(AxError::InvalidInput);
    }
    context
        .legacy_data_size
        .store(size + len + 1, Ordering::Release);
    Ok(())
}

pub fn sys_fsconfig(
    fd: i32,
    cmd: u32,
    key: *const c_char,
    value: *const c_void,
    aux: i32,
) -> AxResult<isize> {
    debug!("sys_fsconfig <= fd: {fd}, cmd: {cmd}, key: {key:p}, value: {value:p}, aux: {aux}");
    const FSCONFIG_SET_FLAG: u32 = 0;
    const FSCONFIG_SET_STRING: u32 = 1;
    const FSCONFIG_SET_BINARY: u32 = 2;
    const FSCONFIG_SET_PATH: u32 = 3;
    const FSCONFIG_SET_PATH_EMPTY: u32 = 4;
    const FSCONFIG_SET_FD: u32 = 5;
    const FSCONFIG_CMD_CREATE: u32 = 6;
    const FSCONFIG_CMD_RECONFIGURE: u32 = 7;
    const FSCONFIG_CMD_CREATE_EXCL: u32 = 8;

    if fd < 0 {
        return Err(AxError::InvalidInput);
    }
    match cmd {
        FSCONFIG_SET_FLAG => {
            if key.is_null() || !value.is_null() || aux != 0 {
                return Err(AxError::InvalidInput);
            }
        }
        FSCONFIG_SET_STRING => {
            if key.is_null() || value.is_null() || aux != 0 {
                return Err(AxError::InvalidInput);
            }
        }
        FSCONFIG_SET_BINARY => {
            if key.is_null() || value.is_null() || aux <= 0 || aux > 1024 * 1024 {
                return Err(AxError::InvalidInput);
            }
        }
        FSCONFIG_SET_PATH | FSCONFIG_SET_PATH_EMPTY => {
            if key.is_null() || value.is_null() || (aux != AT_FDCWD && aux < 0) {
                return Err(AxError::InvalidInput);
            }
        }
        FSCONFIG_SET_FD => {
            if key.is_null() || !value.is_null() || aux < 0 {
                return Err(AxError::InvalidInput);
            }
        }
        FSCONFIG_CMD_CREATE | FSCONFIG_CMD_CREATE_EXCL | FSCONFIG_CMD_RECONFIGURE => {
            if !key.is_null() || !value.is_null() || aux != 0 {
                return Err(AxError::InvalidInput);
            }
        }
        _ => return Err(AxError::OperationNotSupported),
    }

    let file = get_file_like(fd)?;
    let context = file
        .downcast_arc::<FsContextFd>()
        .map_err(|_| AxError::InvalidInput)?;

    match cmd {
        FSCONFIG_SET_FLAG => {
            let key = vm_load_string(key)?;
            if is_common_mount_flag(&key) {
                return Ok(0);
            }
            legacy_add_option(&context, key.len(), None)?;
            Ok(0)
        }
        FSCONFIG_SET_STRING => {
            let key = vm_load_string(key)?;
            let value = vm_load_string(value.cast::<c_char>())?;
            if key == "source" {
                return Ok(0);
            }
            legacy_add_option(&context, key.len(), Some(value.len()))?;
            Ok(0)
        }
        FSCONFIG_SET_BINARY | FSCONFIG_SET_PATH | FSCONFIG_SET_PATH_EMPTY | FSCONFIG_SET_FD => {
            Err(AxError::OperationNotSupported)
        }
        _ => Err(AxError::Unsupported),
    }
}

fn tmpfs_size(options: &str) -> AxResult<Option<u64>> {
    let mut size = None;
    for value in options.split(',').filter_map(|s| s.strip_prefix("size=")) {
        let shift = match value.as_bytes().last().map(u8::to_ascii_lowercase) {
            Some(b'k') => 10,
            Some(b'm') => 20,
            Some(b'g') => 30,
            Some(b't') => 40,
            Some(b'p') => 50,
            Some(b'e') => 60,
            _ => 0,
        };
        let digits = if shift == 0 {
            value
        } else {
            &value[..value.len() - 1]
        };
        size = Some(
            digits
                .parse::<u64>()
                .ok()
                .and_then(|n| n.checked_mul(1 << shift))
                .ok_or(AxError::InvalidInput)?,
        );
    }
    Ok(size)
}

pub fn sys_mount(
    source: *const c_char,
    target: *const c_char,
    fs_type: *const c_char,
    flags: i32,
    data: *const c_void,
) -> AxResult<isize> {
    let flags = flags as u32;
    let propagation = flags & (MS_SHARED | MS_PRIVATE | MS_SLAVE | MS_UNBINDABLE);
    if propagation != 0 || flags & MS_BIND != 0 {
        return mount_view(source, target, flags, propagation);
    }

    if flags & MS_REMOUNT != 0 {
        let target = vm_load_string(target)?;
        let target = FS_CONTEXT.lock().resolve(target)?;
        if !target.is_root_of_mount() {
            return Err(AxError::InvalidInput);
        }
        target.mountpoint().set_read_only(flags & MS_RDONLY != 0);
        return Ok(0);
    }

    if flags & MS_MOVE != 0 {
        let source = vm_load_string(source)?;
        let target = vm_load_string(target)?;
        let ctx = FS_CONTEXT.lock();
        let source = ctx.resolve(source)?;
        let target = ctx.resolve(target)?;
        target.move_mount(&source)?;
        return Ok(0);
    }

    let source = source.nullable().map(vm_load_string).transpose()?;
    let target = vm_load_string(target)?;
    let fs_type = vm_load_string(fs_type)?;
    debug!("sys_mount <= source: {source:?}, target: {target:?}, fs_type: {fs_type:?}");

    let (fs, source_name) = match fs_type.as_str() {
        "tmpfs" => {
            let options = data
                .cast::<c_char>()
                .nullable()
                .map(vm_load_string)
                .transpose()?;
            let limit = tmpfs_size(options.as_deref().unwrap_or_default())?;
            (
                MemoryFs::with_limit(limit),
                source.unwrap_or_else(|| "none".into()),
            )
        }
        "vfat" => {
            let source = source.ok_or(AxError::BadAddress)?;
            (crate::pseudofs::dev::vfat_filesystem(&source)?, source)
        }
        _ => return Err(AxError::NoSuchDevice),
    };

    let target = FS_CONTEXT.lock().resolve(target)?;
    target.mount_with_options(&fs, &source_name, flags & MS_RDONLY != 0)?;

    Ok(0)
}

fn mount_view(
    source: *const c_char,
    target: *const c_char,
    flags: u32,
    propagation: u32,
) -> AxResult<isize> {
    let target = vm_load_string(target)?;
    let ctx = FS_CONTEXT.lock();
    let target = ctx.resolve(target)?;
    let kind = match propagation {
        MS_SHARED => Some(MountPropagation::Shared),
        MS_PRIVATE => Some(MountPropagation::Private),
        MS_SLAVE => Some(MountPropagation::Slave),
        MS_UNBINDABLE => Some(MountPropagation::Unbindable),
        0 => None,
        _ => return Err(AxError::InvalidInput),
    };
    if flags & MS_BIND != 0 {
        if flags & !(MS_BIND | MS_REC | MS_SILENT | propagation) != 0 {
            return Err(AxError::Unsupported);
        }
        let source = ctx.resolve(vm_load_string(source)?)?;
        let recursive = flags & MS_REC != 0;
        let mount = target.bind(&source, recursive)?;
        if let Some(kind) = kind {
            mount
                .root_location()
                .set_mount_propagation(kind, recursive)?;
        }
        return Ok(0);
    }
    if let Some(kind) = kind {
        if flags & !(propagation | MS_REC | MS_SILENT) != 0 {
            return Err(AxError::InvalidInput);
        }
        target.set_mount_propagation(kind, flags & MS_REC != 0)?;
        return Ok(0);
    }

    Err(AxError::InvalidInput)
}

pub fn sys_umount2(target: *const c_char, _flags: i32) -> AxResult<isize> {
    let target = vm_load_string(target)?;
    debug!("sys_umount2 <= target: {target:?}");
    let target = FS_CONTEXT.lock().resolve(target)?;
    target.unmount()?;
    Ok(0)
}
