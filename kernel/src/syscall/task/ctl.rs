// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::sync::Arc;
use core::ffi::c_char;

use axerrno::{AxError, AxResult, LinuxError};
use axtask::current;
use linux_raw_sys::general::{__user_cap_data_struct, __user_cap_header_struct};
use starry_vm::{VmMutPtr, VmPtr, vm_write_slice};

use crate::{
    mm::vm_load_string,
    task::{AsThread, ProcessData, get_process_data},
};

const CAPABILITY_VERSION_1: u32 = 0x19980330;
const CAPABILITY_VERSION_2: u32 = 0x20071026;
const CAPABILITY_VERSION_3: u32 = 0x20080522;

fn validate_cap_header(
    header_ptr: *mut __user_cap_header_struct,
) -> AxResult<(usize, Arc<ProcessData>)> {
    // FIXME: AnyBitPattern
    let mut header = unsafe { header_ptr.vm_read_uninit()?.assume_init() };
    let words = match header.version {
        CAPABILITY_VERSION_1 => 1,
        CAPABILITY_VERSION_2 | CAPABILITY_VERSION_3 => 2,
        _ => {
            header.version = CAPABILITY_VERSION_3;
            header_ptr.vm_write(header)?;
            return Err(AxError::InvalidInput);
        }
    };
    if header.pid < 0 {
        // A negative user PID is EINVAL, not an unsigned lookup yielding ESRCH.
        return Err(AxError::InvalidInput);
    }
    let process = get_process_data(header.pid as u32)?;
    Ok((words, process))
}

pub fn sys_capget(
    header: *mut __user_cap_header_struct,
    data: *mut __user_cap_data_struct,
) -> AxResult<isize> {
    let (words, process) = validate_cap_header(header)?;
    let capabilities = process.capabilities();
    for index in 0..words {
        data.wrapping_add(index).vm_write(__user_cap_data_struct {
            effective: capabilities.effective[index],
            permitted: capabilities.permitted[index],
            inheritable: capabilities.inheritable[index],
        })?;
    }
    Ok(0)
}

pub fn sys_capset(
    header: *mut __user_cap_header_struct,
    data: *mut __user_cap_data_struct,
) -> AxResult<isize> {
    let (words, process) = validate_cap_header(header)?;
    let current_process = current().as_thread().proc_data.clone();
    if !Arc::ptr_eq(&process, &current_process) {
        return Err(AxError::from(LinuxError::EPERM));
    }

    let old = process.capabilities();
    let mut next = old;
    for index in 0..words {
        let values = unsafe { data.wrapping_add(index).vm_read_uninit()?.assume_init() };
        if values.permitted & !old.permitted[index] != 0
            || values.effective & !values.permitted != 0
            || values.inheritable & !(old.inheritable[index] | old.permitted[index]) != 0
        {
            return Err(AxError::from(LinuxError::EPERM));
        }
        next.effective[index] = values.effective;
        next.permitted[index] = values.permitted;
        next.inheritable[index] = values.inheritable;
    }
    process.set_capabilities(next);
    Ok(0)
}

pub fn sys_umask(mask: u32) -> AxResult<isize> {
    let curr = current();
    let old = curr.as_thread().proc_data.replace_umask(mask);
    Ok(old as isize)
}

pub fn sys_reboot(magic1: u32, magic2: u32, cmd: u32, _arg: usize) -> AxResult<isize> {
    use linux_raw_sys::general::*;

    if current().as_thread().proc_data.credentials().effective_uid != 0 {
        return Err(AxError::from(LinuxError::EPERM));
    }
    if magic1 != LINUX_REBOOT_MAGIC1
        || !matches!(
            magic2,
            LINUX_REBOOT_MAGIC2
                | LINUX_REBOOT_MAGIC2A
                | LINUX_REBOOT_MAGIC2B
                | LINUX_REBOOT_MAGIC2C
        )
    {
        return Err(AxError::InvalidInput);
    }
    match cmd {
        LINUX_REBOOT_CMD_CAD_ON | LINUX_REBOOT_CMD_CAD_OFF => Ok(0),
        LINUX_REBOOT_CMD_RESTART
        | LINUX_REBOOT_CMD_RESTART2
        | LINUX_REBOOT_CMD_HALT
        | LINUX_REBOOT_CMD_POWER_OFF
        | LINUX_REBOOT_CMD_SW_SUSPEND
        | LINUX_REBOOT_CMD_KEXEC => Err(AxError::Unsupported),
        _ => Err(AxError::InvalidInput),
    }
}

pub fn sys_setreuid(ruid: u32, euid: u32) -> AxResult<isize> {
    let data = current().as_thread().proc_data.clone();
    let mut ids = data.credentials();
    let old_real = ids.real_uid;
    let old_effective = ids.effective_uid;
    let old_saved = ids.saved_uid;
    let has_root = old_effective == 0;
    let new_real = (ruid != u32::MAX).then_some(ruid);
    let new_effective = (euid != u32::MAX).then_some(euid);

    if !has_root
        && (new_real.is_some_and(|uid| uid != old_real && uid != old_effective)
            || new_effective
                .is_some_and(|uid| uid != old_real && uid != old_effective && uid != old_saved))
    {
        return Err(AxError::from(axerrno::LinuxError::EPERM));
    }

    if let Some(uid) = new_real {
        ids.real_uid = uid;
    }
    if let Some(uid) = new_effective {
        ids.effective_uid = uid;
    }
    if new_real.is_some() || new_effective.is_some_and(|uid| uid != old_real) {
        ids.saved_uid = ids.effective_uid;
    }
    ids.fsuid = ids.effective_uid;
    data.set_credentials(ids);
    Ok(0)
}

pub fn sys_setresuid(ruid: u32, euid: u32, suid: u32) -> AxResult<isize> {
    let data = current().as_thread().proc_data.clone();
    let mut ids = data.credentials();
    let has_root = ids.effective_uid == 0;
    let requested = [ruid, euid, suid]
        .into_iter()
        .filter(|uid| *uid != u32::MAX);
    if !has_root
        && requested
            .clone()
            .any(|uid| uid != ids.real_uid && uid != ids.effective_uid && uid != ids.saved_uid)
    {
        return Err(AxError::from(axerrno::LinuxError::EPERM));
    }
    if ruid != u32::MAX {
        ids.real_uid = ruid;
    }
    if euid != u32::MAX {
        ids.effective_uid = euid;
    }
    if suid != u32::MAX {
        ids.saved_uid = suid;
    }
    ids.fsuid = ids.effective_uid;
    data.set_credentials(ids);
    Ok(0)
}

pub fn sys_setresgid(rgid: u32, egid: u32, sgid: u32) -> AxResult<isize> {
    let data = current().as_thread().proc_data.clone();
    let mut ids = data.credentials();
    let has_root = ids.effective_uid == 0;
    let requested = [rgid, egid, sgid]
        .into_iter()
        .filter(|gid| *gid != u32::MAX);
    if !has_root
        && requested
            .clone()
            .any(|gid| gid != ids.real_gid && gid != ids.effective_gid && gid != ids.saved_gid)
    {
        return Err(AxError::from(axerrno::LinuxError::EPERM));
    }
    if rgid != u32::MAX {
        ids.real_gid = rgid;
    }
    if egid != u32::MAX {
        ids.effective_gid = egid;
    }
    if sgid != u32::MAX {
        ids.saved_gid = sgid;
    }
    ids.fsgid = ids.effective_gid;
    data.set_credentials(ids);
    Ok(0)
}

pub fn sys_setregid(rgid: u32, egid: u32) -> AxResult<isize> {
    let data = current().as_thread().proc_data.clone();
    let mut ids = data.credentials();
    let old_real = ids.real_gid;
    let old_effective = ids.effective_gid;
    let old_saved = ids.saved_gid;
    let has_root = ids.effective_uid == 0;
    let new_real = (rgid != u32::MAX).then_some(rgid);
    let new_effective = (egid != u32::MAX).then_some(egid);

    if !has_root
        && (new_real.is_some_and(|gid| gid != old_real && gid != old_effective)
            || new_effective
                .is_some_and(|gid| gid != old_real && gid != old_effective && gid != old_saved))
    {
        return Err(AxError::from(axerrno::LinuxError::EPERM));
    }

    if let Some(gid) = new_real {
        ids.real_gid = gid;
    }
    if let Some(gid) = new_effective {
        ids.effective_gid = gid;
    }
    if new_real.is_some() || new_effective.is_some_and(|gid| gid != old_real) {
        ids.saved_gid = ids.effective_gid;
    }
    ids.fsgid = ids.effective_gid;
    data.set_credentials(ids);
    Ok(0)
}

pub fn sys_get_mempolicy(
    _policy: *mut i32,
    _nodemask: *mut usize,
    _maxnode: usize,
    _addr: usize,
    _flags: usize,
) -> AxResult<isize> {
    warn!("Dummy get_mempolicy called");
    Ok(0)
}

/// prctl() is called with a first argument describing what to do, and further
/// arguments with a significance depending on the first one.
/// The first argument can be:
/// - PR_SET_NAME: set the name of the calling thread, using the value pointed to by `arg2`
/// - PR_GET_NAME: get the name of the calling
/// - PR_SET_SECCOMP: enable seccomp mode, with the mode specified in `arg2`
/// - PR_MCE_KILL: set the machine check exception policy
/// - PR_SET_MM options: set various memory management options (start/end code/data/brk/stack)
pub fn sys_prctl(
    option: u32,
    arg2: usize,
    arg3: usize,
    arg4: usize,
    arg5: usize,
) -> AxResult<isize> {
    use linux_raw_sys::prctl::*;

    debug!("sys_prctl <= option: {option}, args: {arg2}, {arg3}, {arg4}, {arg5}");

    match option {
        PR_SET_PDEATHSIG => {
            // Linux accepts zero (clear) or signal numbers 1..=64.
            if arg2 > 64 {
                return Err(AxError::InvalidInput);
            }
            current().as_thread().set_pdeath_signal(arg2 as u32);
        }
        PR_GET_PDEATHSIG => {
            let signal = current().as_thread().pdeath_signal();
            (arg2 as *mut i32).vm_write(signal as i32)?;
        }
        PR_SET_NAME => {
            let s = vm_load_string(arg2 as *const c_char)?;
            current().set_name(&s);
        }
        PR_GET_NAME => {
            let name = current().name();
            let len = name.len().min(15);
            let mut buf = [0; 16];
            buf[..len].copy_from_slice(&name.as_bytes()[..len]);
            vm_write_slice(arg2 as _, &buf)?;
        }
        PR_SET_SECCOMP => {}
        PR_MCE_KILL => {}
        PR_SET_MM => {
            // not implemented; but avoid annoying warnings
            return Err(AxError::InvalidInput);
        }
        _ => {
            warn!("sys_prctl: unsupported option {option}");
            return Err(AxError::InvalidInput);
        }
    }

    Ok(0)
}
