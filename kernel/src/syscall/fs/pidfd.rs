// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use axerrno::{AxError, AxResult};
use bitflags::bitflags;
use starry_signal::SignalInfo;

use crate::{
    file::{FileLike, PidFd, add_file_like},
    syscall::signal::make_queue_signal_info,
    task::{AsThread, get_process_data, get_task, send_user_signal_to_process},
};

bitflags! {
    #[derive(Debug, Clone, Copy, Default)]
    pub struct PidFdFlags: u32 {
        const NONBLOCK = 2048;
        const THREAD = 128;
    }
}

pub fn sys_pidfd_open(pid: u32, flags: u32) -> AxResult<isize> {
    debug!("sys_pidfd_open <= pid: {pid}, flags: {flags}");

    if (pid as i32) <= 0 {
        return Err(AxError::InvalidInput);
    }
    let flags = PidFdFlags::from_bits(flags).ok_or(AxError::InvalidInput)?;

    let fd = if flags.contains(PidFdFlags::THREAD) {
        let task = get_task(pid)?;
        let thread = task.as_thread();
        PidFd::new_thread(thread.tid(), thread)
    } else {
        PidFd::new_process(&get_process_data(pid)?)
    };
    if flags.contains(PidFdFlags::NONBLOCK) {
        fd.set_nonblocking(true)?;
    }

    fd.add_to_fd_table(true).map(|fd| fd as _)
}

pub fn sys_pidfd_getfd(pidfd: i32, target_fd: i32, flags: u32) -> AxResult<isize> {
    debug!("sys_pidfd_getfd <= pidfd: {pidfd}, target_fd: {target_fd}, flags: {flags}");

    let pidfd = PidFd::from_fd(pidfd)?;
    let task = pidfd.target_task()?;
    let file = task
        .as_thread()
        .with_fd_table(|fd_table| {
            fd_table
                .read()
                .get(target_fd as usize)
                .map(|fd| fd.inner.clone())
        })
        .ok_or(AxError::NoSuchProcess)?
        .ok_or(AxError::BadFileDescriptor)?;
    add_file_like(file, true).map(|fd| fd as _)
}

pub fn sys_pidfd_send_signal(
    pidfd: i32,
    signo: u32,
    sig: *mut SignalInfo,
    flags: u32,
) -> AxResult<isize> {
    if flags != 0 {
        return Err(AxError::InvalidInput);
    }

    let pidfd = PidFd::from_fd(pidfd)?;
    let pid = pidfd.process_data()?.proc.pid();

    let sig = make_queue_signal_info(pid, signo, sig)?;
    send_user_signal_to_process(pid, sig)?;
    Ok(0)
}
