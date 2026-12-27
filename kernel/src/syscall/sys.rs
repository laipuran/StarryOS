// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::vec;
use core::{ffi::c_char, mem::MaybeUninit};

use axconfig::ARCH;
use axerrno::{AxError, AxResult, LinuxError};
use axfs::FS_CONTEXT;
use axtask::current;
use linux_raw_sys::{
    general::{GRND_INSECURE, GRND_NONBLOCK, GRND_RANDOM},
    system::{new_utsname, sysinfo},
};
use starry_vm::{VmMutPtr, vm_read_slice, vm_write_slice};

use crate::{
    config::UTS_RELEASE,
    task::{AsThread, processes},
};

pub fn sys_getuid() -> AxResult<isize> {
    Ok(current().as_thread().proc_data.credentials().real_uid as isize)
}

pub fn sys_geteuid() -> AxResult<isize> {
    Ok(current().as_thread().proc_data.credentials().effective_uid as isize)
}

pub fn sys_getgid() -> AxResult<isize> {
    Ok(current().as_thread().proc_data.credentials().real_gid as isize)
}

pub fn sys_getegid() -> AxResult<isize> {
    Ok(current().as_thread().proc_data.credentials().effective_gid as isize)
}

pub fn sys_getresuid(real: *mut u32, effective: *mut u32, saved: *mut u32) -> AxResult<isize> {
    let ids = current().as_thread().proc_data.credentials();
    real.vm_write(ids.real_uid)?;
    effective.vm_write(ids.effective_uid)?;
    saved.vm_write(ids.saved_uid)?;
    Ok(0)
}

pub fn sys_getresgid(real: *mut u32, effective: *mut u32, saved: *mut u32) -> AxResult<isize> {
    let ids = current().as_thread().proc_data.credentials();
    real.vm_write(ids.real_gid)?;
    effective.vm_write(ids.effective_gid)?;
    saved.vm_write(ids.saved_gid)?;
    Ok(0)
}

pub fn sys_setuid(uid: u32) -> AxResult<isize> {
    debug!("sys_setuid <= uid: {uid}");
    if uid == u32::MAX {
        return Err(AxError::InvalidInput);
    }
    let curr = current();
    let data = curr.as_thread().proc_data.clone();
    let mut credentials = data.credentials();
    if credentials.effective_uid == 0 {
        credentials.real_uid = uid;
        credentials.effective_uid = uid;
        credentials.saved_uid = uid;
    } else if [credentials.real_uid, credentials.saved_uid].contains(&uid) {
        credentials.effective_uid = uid;
    } else {
        return Err(AxError::from(LinuxError::EPERM));
    }
    credentials.fsuid = credentials.effective_uid;
    data.set_credentials(credentials);
    Ok(0)
}

pub fn sys_setgid(gid: u32) -> AxResult<isize> {
    debug!("sys_setgid <= gid: {gid}");
    if gid == u32::MAX {
        return Err(AxError::InvalidInput);
    }
    let curr = current();
    let data = curr.as_thread().proc_data.clone();
    let mut credentials = data.credentials();
    if credentials.effective_uid == 0 {
        credentials.real_gid = gid;
        credentials.effective_gid = gid;
        credentials.saved_gid = gid;
    } else if [credentials.real_gid, credentials.saved_gid].contains(&gid) {
        credentials.effective_gid = gid;
    } else {
        return Err(AxError::from(LinuxError::EPERM));
    }
    credentials.fsgid = credentials.effective_gid;
    data.set_credentials(credentials);
    Ok(0)
}

pub fn sys_setfsuid(uid: u32) -> AxResult<isize> {
    debug!("sys_setfsuid <= uid: {uid}");
    let data = current().as_thread().proc_data.clone();
    let mut credentials = data.credentials();
    let old_fsuid = credentials.fsuid;
    if uid != u32::MAX
        && (credentials.effective_uid == 0
            || uid == credentials.real_uid
            || uid == credentials.effective_uid
            || uid == credentials.saved_uid
            || uid == old_fsuid)
    {
        credentials.fsuid = uid;
        data.set_credentials(credentials);
    }
    Ok(old_fsuid as isize)
}

pub fn sys_setfsgid(gid: u32) -> AxResult<isize> {
    debug!("sys_setfsgid <= gid: {gid}");
    let data = current().as_thread().proc_data.clone();
    let mut credentials = data.credentials();
    let old_fsgid = credentials.fsgid;
    if gid != u32::MAX
        && (credentials.effective_uid == 0
            || gid == credentials.real_gid
            || gid == credentials.effective_gid
            || gid == credentials.saved_gid
            || gid == old_fsgid)
    {
        credentials.fsgid = gid;
        data.set_credentials(credentials);
    }
    Ok(old_fsgid as isize)
}

pub fn sys_getgroups(size: i32, list: *mut u32) -> AxResult<isize> {
    debug!("sys_getgroups <= size: {size}");
    if size < 0 {
        return Err(AxError::InvalidInput);
    }
    let groups = current().as_thread().proc_data.supplementary_groups();
    if size == 0 {
        return Ok(groups.len() as isize);
    }
    if size < groups.len() as i32 {
        return Err(AxError::InvalidInput);
    }
    vm_write_slice(list, &groups)?;
    Ok(groups.len() as isize)
}

pub fn sys_setgroups(size: usize, list: *const u32) -> AxResult<isize> {
    let data = current().as_thread().proc_data.clone();
    if data.credentials().effective_uid != 0 {
        return Err(AxError::from(axerrno::LinuxError::EPERM));
    }
    if size > 65_536 {
        return Err(AxError::InvalidInput);
    }

    let mut groups = vec![MaybeUninit::<u32>::uninit(); size];
    if size != 0 {
        vm_read_slice(list, &mut groups)?;
    }
    let groups = groups
        .into_iter()
        .map(|group| unsafe { group.assume_init() })
        .collect();
    data.set_supplementary_groups(groups);
    Ok(0)
}

const fn pad_str(info: &str) -> [c_char; 65] {
    let mut data: [c_char; 65] = [0; 65];
    // this needs #![feature(const_copy_from_slice)]
    // data[..info.len()].copy_from_slice(info.as_bytes());
    unsafe {
        core::ptr::copy_nonoverlapping(info.as_ptr().cast(), data.as_mut_ptr(), info.len());
    }
    data
}

const UTSNAME: new_utsname = new_utsname {
    sysname: pad_str("Linux"),
    nodename: pad_str("starry"),
    release: pad_str(UTS_RELEASE),
    version: pad_str(UTS_RELEASE),
    machine: pad_str(ARCH),
    domainname: pad_str("https://github.com/Starry-OS/StarryOS"),
};

pub fn sys_uname(name: *mut new_utsname) -> AxResult<isize> {
    name.vm_write(UTSNAME)?;
    Ok(0)
}

pub fn sys_sysinfo(info: *mut sysinfo) -> AxResult<isize> {
    // FIXME: Zeroable
    let mut kinfo: sysinfo = unsafe { core::mem::zeroed() };
    kinfo.procs = processes().len() as _;
    kinfo.mem_unit = 1;
    info.vm_write(kinfo)?;
    Ok(0)
}

pub fn sys_syslog(kind: i32, buf: *mut c_char, len: isize) -> AxResult<isize> {
    const SYSLOG_ACTION_READ_ALL: i32 = 3;
    const SYSLOG_ACTION_SIZE_BUFFER: i32 = 10;

    let unrestricted = kind == SYSLOG_ACTION_READ_ALL || kind == SYSLOG_ACTION_SIZE_BUFFER;
    if !unrestricted && current().as_thread().proc_data.credentials().effective_uid != 0 {
        return Err(AxError::from(LinuxError::EPERM));
    }

    match kind {
        // CLOSE, OPEN, CLEAR, CONSOLE_OFF, CONSOLE_ON
        0 | 1 | 5 | 6 | 7 => Ok(0),
        // READ, READ_ALL, READ_CLEAR (empty log)
        2..=4 => {
            if buf.is_null() || len < 0 {
                return Err(AxError::InvalidInput);
            }
            Ok(0)
        }
        // CONSOLE_LEVEL
        8 => {
            if !(1..=8).contains(&len) {
                return Err(AxError::InvalidInput);
            }
            Ok(0)
        }
        // SIZE_UNREAD, SIZE_BUFFER
        9 | 10 => Ok(0),
        _ => Err(AxError::InvalidInput),
    }
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct GetRandomFlags: u32 {
        const NONBLOCK = GRND_NONBLOCK;
        const RANDOM = GRND_RANDOM;
        const INSECURE = GRND_INSECURE;
    }
}

pub fn sys_getrandom(buf: *mut u8, len: usize, flags: u32) -> AxResult<isize> {
    let flags = GetRandomFlags::from_bits(flags).ok_or(AxError::InvalidInput)?;
    if flags.contains(GetRandomFlags::INSECURE | GetRandomFlags::RANDOM) {
        return Err(AxError::InvalidInput);
    }
    if len == 0 {
        return Ok(0);
    }

    debug!("sys_getrandom <= buf: {buf:p}, len: {len}, flags: {flags:?}");

    let path = if flags.contains(GetRandomFlags::RANDOM) {
        "/dev/random"
    } else {
        "/dev/urandom"
    };

    let f = FS_CONTEXT.lock().resolve(path)?;
    let mut kbuf = vec![0; len];
    let len = f.entry().as_file()?.read_at(&mut kbuf, 0)?;

    vm_write_slice(buf, &kbuf)?;

    Ok(len as _)
}

pub fn sys_seccomp(_op: u32, _flags: u32, _args: *const ()) -> AxResult<isize> {
    warn!("dummy sys_seccomp");
    Ok(0)
}

#[cfg(target_arch = "riscv64")]
pub fn sys_riscv_flush_icache() -> AxResult<isize> {
    riscv::asm::fence_i();
    Ok(0)
}
