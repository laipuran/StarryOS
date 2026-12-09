use axerrno::{AxError, AxResult};
use axsync::Mutex;
use axtask::current;
use starry_process::Pid;

use crate::task::{AsThread, get_process_data, get_process_group, register_process_group};

static JOB_CONTROL: Mutex<()> = Mutex::new(());

pub fn sys_getsid(pid: Pid) -> AxResult<isize> {
    Ok(get_process_data(pid)?.proc.group().session().sid() as _)
}

pub fn sys_setsid() -> AxResult<isize> {
    let _job = JOB_CONTROL.lock();
    let curr = current();
    let proc = &curr.as_thread().proc_data.proc;
    if get_process_group(proc.pid()).is_ok() {
        return Err(AxError::OperationNotPermitted);
    }

    let (session, group) = proc
        .create_session()
        .ok_or(AxError::OperationNotPermitted)?;
    register_process_group(&group);
    Ok(session.sid() as _)
}

pub fn sys_getpgid(pid: Pid) -> AxResult<isize> {
    Ok(get_process_data(pid)?.proc.group().pgid() as _)
}

pub fn sys_setpgid(pid: Pid, pgid: Pid) -> AxResult<isize> {
    if (pgid as i32) < 0 {
        return Err(AxError::InvalidInput);
    }
    let _job = JOB_CONTROL.lock();
    let curr = current();
    let caller = &curr.as_thread().proc_data.proc;
    let target = get_process_data(pid)?;
    let proc = &target.proc;
    let session = proc.group().session();
    if proc.pid() != caller.pid() {
        if !proc
            .parent()
            .is_some_and(|parent| parent.pid() == caller.pid())
        {
            return Err(AxError::NoSuchProcess);
        }
        if session.sid() != caller.group().session().sid() {
            return Err(AxError::OperationNotPermitted);
        }
        if target.did_exec() {
            return Err(AxError::PermissionDenied);
        }
    }
    if session.sid() == proc.pid() {
        return Err(AxError::OperationNotPermitted);
    }

    let pgid = if pgid == 0 { proc.pid() } else { pgid };
    match get_process_group(pgid) {
        Ok(group) => {
            if !proc.move_to_group(&group) {
                return Err(AxError::OperationNotPermitted);
            }
        }
        Err(_) if pgid == proc.pid() => {
            if let Some(group) = proc.create_group() {
                register_process_group(&group);
            }
        }
        Err(_) => return Err(AxError::OperationNotPermitted),
    }
    Ok(0)
}

// TODO: job control
