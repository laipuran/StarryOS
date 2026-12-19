use alloc::{string::String, vec::Vec};
use core::ffi::{c_char, c_int};

use axerrno::{AxError, AxResult, LinuxError};
use axfs_ng_vfs::{Location, NodeType, XATTR_CREATE, XATTR_REPLACE};
use linux_raw_sys::general::{AT_EMPTY_PATH, AT_FDCWD, AT_SYMLINK_NOFOLLOW};
use starry_vm::vm_write_slice;

use crate::{
    file::{ResolveAtResult, resolve_at},
    mm::{UserConstPtr, vm_load_string},
};

const XATTR_NAME_MAX: usize = 255;
const XATTR_SIZE_MAX: usize = 65536;
const XATTR_NAMESPACES: [&str; 4] = ["user.", "trusted.", "security.", "system."];

fn load_xattr_name(name: *const c_char) -> AxResult<String> {
    let name = vm_load_string(name)?;
    if name.is_empty() || name.len() > XATTR_NAME_MAX {
        return Err(AxError::from(LinuxError::ERANGE));
    }
    if !XATTR_NAMESPACES
        .iter()
        .any(|prefix| name.starts_with(prefix))
    {
        return Err(AxError::from(LinuxError::EOPNOTSUPP));
    }
    Ok(name)
}

fn validate_xattr_flags(flags: u32) -> AxResult<()> {
    let mask = XATTR_CREATE | XATTR_REPLACE;
    if flags & !mask != 0 || flags == mask {
        return Err(AxError::InvalidInput);
    }
    Ok(())
}

fn load_xattr_value(value: *const u8, size: usize) -> AxResult<Vec<u8>> {
    if size > XATTR_SIZE_MAX {
        return Err(AxError::from(LinuxError::E2BIG));
    }
    if size == 0 {
        return Ok(Vec::new());
    }
    Ok(UserConstPtr::<u8>::from(value).get_as_slice(size)?.to_vec())
}

fn resolve_path_location(path: *const c_char, nofollow: bool) -> AxResult<Location> {
    let path = vm_load_string(path)?;
    let flags = if nofollow { AT_SYMLINK_NOFOLLOW } else { 0 };
    resolve_at(AT_FDCWD, Some(path.as_str()), flags)?
        .into_file()
        .ok_or(AxError::BadFileDescriptor)
}

fn resolve_fd_location(fd: c_int) -> AxResult<Location> {
    match resolve_at(fd, None, AT_EMPTY_PATH)? {
        ResolveAtResult::File(location) => Ok(location),
        ResolveAtResult::Other(_) => Err(AxError::BadFileDescriptor),
    }
}

fn set_xattr_at(
    location: &Location,
    name: &str,
    value: *const u8,
    size: usize,
    flags: u32,
) -> AxResult<isize> {
    validate_xattr_flags(flags)?;
    if name.starts_with("user.")
        && !matches!(
            location.node_type(),
            NodeType::RegularFile | NodeType::Directory
        )
    {
        return Err(AxError::from(LinuxError::EPERM));
    }
    let value = load_xattr_value(value, size)?;
    location.set_xattr(name, &value, flags)?;
    Ok(0)
}

fn get_xattr_at(location: &Location, name: &str, value: *mut u8, size: usize) -> AxResult<isize> {
    let data = location.get_xattr(name)?;
    if size == 0 {
        return Ok(data.len() as isize);
    }
    if size < data.len() {
        return Err(AxError::from(LinuxError::ERANGE));
    }
    if !data.is_empty() {
        vm_write_slice(value, &data)?;
    }
    Ok(data.len() as isize)
}

fn list_xattrs_at(location: &Location, list: *mut u8, size: usize) -> AxResult<isize> {
    let mut data = Vec::new();
    for name in location.list_xattrs()? {
        data.extend_from_slice(name.as_bytes());
        data.push(0);
    }
    if size == 0 {
        return Ok(data.len() as isize);
    }
    if size < data.len() {
        return Err(AxError::from(LinuxError::ERANGE));
    }
    if !data.is_empty() {
        vm_write_slice(list, &data)?;
    }
    Ok(data.len() as isize)
}

pub fn sys_setxattr(
    path: *const c_char,
    name: *const c_char,
    value: *const u8,
    size: usize,
    flags: u32,
) -> AxResult<isize> {
    let location = resolve_path_location(path, false)?;
    let name = load_xattr_name(name)?;
    set_xattr_at(&location, &name, value, size, flags)
}

pub fn sys_lsetxattr(
    path: *const c_char,
    name: *const c_char,
    value: *const u8,
    size: usize,
    flags: u32,
) -> AxResult<isize> {
    let location = resolve_path_location(path, true)?;
    let name = load_xattr_name(name)?;
    set_xattr_at(&location, &name, value, size, flags)
}

pub fn sys_fsetxattr(
    fd: c_int,
    name: *const c_char,
    value: *const u8,
    size: usize,
    flags: u32,
) -> AxResult<isize> {
    let location = resolve_fd_location(fd)?;
    let name = load_xattr_name(name)?;
    set_xattr_at(&location, &name, value, size, flags)
}

pub fn sys_getxattr(
    path: *const c_char,
    name: *const c_char,
    value: *mut u8,
    size: usize,
) -> AxResult<isize> {
    let location = resolve_path_location(path, false)?;
    let name = load_xattr_name(name)?;
    get_xattr_at(&location, &name, value, size)
}

pub fn sys_lgetxattr(
    path: *const c_char,
    name: *const c_char,
    value: *mut u8,
    size: usize,
) -> AxResult<isize> {
    let location = resolve_path_location(path, true)?;
    let name = load_xattr_name(name)?;
    get_xattr_at(&location, &name, value, size)
}

pub fn sys_fgetxattr(
    fd: c_int,
    name: *const c_char,
    value: *mut u8,
    size: usize,
) -> AxResult<isize> {
    let location = resolve_fd_location(fd)?;
    let name = load_xattr_name(name)?;
    get_xattr_at(&location, &name, value, size)
}

pub fn sys_listxattr(path: *const c_char, list: *mut u8, size: usize) -> AxResult<isize> {
    let location = resolve_path_location(path, false)?;
    list_xattrs_at(&location, list, size)
}

pub fn sys_llistxattr(path: *const c_char, list: *mut u8, size: usize) -> AxResult<isize> {
    let location = resolve_path_location(path, true)?;
    list_xattrs_at(&location, list, size)
}

pub fn sys_flistxattr(fd: c_int, list: *mut u8, size: usize) -> AxResult<isize> {
    let location = resolve_fd_location(fd)?;
    list_xattrs_at(&location, list, size)
}

pub fn sys_removexattr(path: *const c_char, name: *const c_char) -> AxResult<isize> {
    let location = resolve_path_location(path, false)?;
    let name = load_xattr_name(name)?;
    location.remove_xattr(&name)?;
    Ok(0)
}

pub fn sys_lremovexattr(path: *const c_char, name: *const c_char) -> AxResult<isize> {
    let location = resolve_path_location(path, true)?;
    let name = load_xattr_name(name)?;
    location.remove_xattr(&name)?;
    Ok(0)
}

pub fn sys_fremovexattr(fd: c_int, name: *const c_char) -> AxResult<isize> {
    let location = resolve_fd_location(fd)?;
    let name = load_xattr_name(name)?;
    location.remove_xattr(&name)?;
    Ok(0)
}
