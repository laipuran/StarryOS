use core::ffi::{c_char, c_void};

use axerrno::{AxError, AxResult};
use axfs::FS_CONTEXT;
use axfs_ng_vfs::MountPropagation;
use linux_raw_sys::general::{
    MS_BIND, MS_MOVE, MS_PRIVATE, MS_RDONLY, MS_REC, MS_REMOUNT, MS_SHARED, MS_SILENT, MS_SLAVE,
    MS_UNBINDABLE,
};
use starry_vm::VmPtr;

use crate::{mm::vm_load_string, pseudofs::MemoryFs};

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
