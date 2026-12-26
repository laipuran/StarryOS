// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::vec::Vec;
use core::{future::poll_fn, task::Poll};

use axerrno::{AxError, AxResult, LinuxError};
use axpoll::{PollSet, PollSetGuard};
use axtask::{
    current,
    future::{block_on, interruptible},
};
use bitflags::bitflags;
use linux_raw_sys::general::{
    __WALL, __WCLONE, __WNOTHREAD, CLD_CONTINUED, CLD_EXITED, CLD_KILLED, CLD_STOPPED, P_ALL,
    P_PGID, P_PID, P_PIDFD, SIGCHLD, WCONTINUED, WEXITED, WNOHANG, WNOWAIT, WUNTRACED, siginfo,
};
use starry_process::{Pid, Process};
use starry_vm::{VmMutPtr, VmPtr};

use crate::task::{AsThread, clear_zombie_signal_info, release_pid};

bitflags! {
    #[derive(Debug)]
    struct WaitOptions: u32 {
        /// Do not block when there are no processes wishing to report status.
        const WNOHANG = WNOHANG;
        /// Report the status of selected processes which are stopped due to a
        /// `SIGTTIN`, `SIGTTOU`, `SIGTSTP`, or `SIGSTOP` signal.
        const WUNTRACED = WUNTRACED;
        /// Report the status of selected processes which have terminated.
        const WEXITED = WEXITED;
        /// Report the status of selected processes that have continued from a
        /// job control stop by receiving a `SIGCONT` signal.
        const WCONTINUED = WCONTINUED;
        /// Don't reap, just poll status.
        const WNOWAIT = WNOWAIT;

        /// Don't wait on children of other threads in this group
        const WNOTHREAD = __WNOTHREAD;
        /// Wait on all children, regardless of type
        const WALL = __WALL;
        /// Wait for "clone" children only.
        const WCLONE = __WCLONE;
    }
}

#[derive(Debug, Clone, Copy)]
enum WaitPid {
    /// Wait for any child process
    Any,
    /// Wait for the child whose process ID is equal to the value.
    Pid(Pid),
    /// Wait for any child process whose process group ID is equal to the value.
    Pgid(Pid),
}

impl WaitPid {
    fn apply(&self, child: &Process) -> bool {
        match self {
            WaitPid::Any => true,
            WaitPid::Pid(pid) => child.pid() == *pid,
            WaitPid::Pgid(pgid) => child.group().pgid() == *pgid,
        }
    }

    fn children(&self, proc: &Process) -> AxResult<Vec<alloc::sync::Arc<Process>>> {
        let mut children = proc.children();
        children.retain(|child| self.apply(child));
        if children.is_empty() {
            return Err(AxError::from(LinuxError::ECHILD));
        }
        Ok(children)
    }
}

fn wait_for_child(event: &PollSet, check: impl Fn() -> AxResult<Option<isize>>) -> AxResult<isize> {
    loop {
        let mut guard = PollSetGuard::new(event);
        let result = block_on(interruptible(poll_fn(|cx| {
            if let Some(result) = check().transpose() {
                return Poll::Ready(result);
            }
            event.register(cx.waker());
            guard.arm(cx.waker());
            // A child may change state before the waiter is registered.
            check().transpose().map_or(Poll::Pending, Poll::Ready)
        })));
        match result {
            Ok(result) => return result,
            Err(_) => match check() {
                Ok(Some(result)) => return Ok(result),
                Ok(None) if !crate::task::has_deliverable_signal() => {
                    // A signal can be delivered before its sender sets the
                    // task's interrupt flag. Do not expose that late wakeup
                    // as EINTR after the signal has already been handled.
                    continue;
                }
                Ok(None) => return Err(AxError::Interrupted),
                Err(error) => return Err(error),
            },
        }
    }
}

pub fn sys_waitpid(pid: i32, exit_code: *mut i32, options: u32) -> AxResult<isize> {
    const WAITPID_OPTIONS: u32 = WNOHANG | WUNTRACED | WCONTINUED | __WNOTHREAD | __WALL | __WCLONE;
    if options & !WAITPID_OPTIONS != 0 {
        return Err(AxError::InvalidInput);
    }
    let options = WaitOptions::from_bits(options).ok_or(AxError::InvalidInput)?;
    info!("sys_waitpid <= pid: {pid:?}, options: {options:?}");

    let curr = current();
    let proc_data = &curr.as_thread().proc_data;
    let proc = &proc_data.proc;

    let pid = if pid == -1 {
        WaitPid::Any
    } else if pid == 0 {
        WaitPid::Pgid(proc.group().pgid())
    } else if pid > 0 {
        WaitPid::Pid(pid as _)
    } else {
        let pgid = pid.checked_neg().ok_or(AxError::NoSuchProcess)? as _;
        crate::task::get_process_group(pgid)?;
        WaitPid::Pgid(pgid)
    };

    // FIXME: add back support for WALL & WCLONE, since ProcessData may drop before
    // Process now.
    let check_children = || {
        // Reparenting can change the set of eligible children while we sleep.
        let children = pid.children(proc)?;
        if let Some(child) = children.iter().find(|child| child.is_zombie()) {
            let child_pid = child.pid();
            if !options.contains(WaitOptions::WNOWAIT) {
                clear_zombie_signal_info(child_pid);
                child.free();
                release_pid(child_pid);
            }
            if let Some(exit_code) = exit_code.nullable() {
                exit_code.vm_write(child.exit_code())?;
            }
            Ok(Some(child_pid as _))
        } else {
            let status_event = children.iter().find_map(|child| {
                let data = crate::task::get_process_data(child.pid()).ok()?;
                let status = data.wait_status();
                let kind = status >> 8;
                let requested = match kind {
                    1 => options.contains(WaitOptions::WUNTRACED),
                    2 => options.contains(WaitOptions::WCONTINUED),
                    _ => false,
                };
                requested.then_some((child, data, status))
            });
            if let Some((child, data, status)) = status_event {
                let wait_status = match status >> 8 {
                    1 => (((status & 0xff) as i32) << 8) | 0x7f,
                    2 => 0xffff,
                    _ => unreachable!(),
                };
                if let Some(exit_code) = exit_code.nullable() {
                    exit_code.vm_write(wait_status)?;
                }
                data.consume_wait_status(status);
                Ok(Some(child.pid() as _))
            } else if options.contains(WaitOptions::WNOHANG) {
                Ok(Some(0))
            } else {
                Ok(None)
            }
        }
    };

    let result = wait_for_child(&proc_data.child_exit_event, check_children);
    axtask::reap_exited_tasks();
    result
}

pub fn sys_waitid(
    idtype: u32,
    id: u32,
    infop: *mut siginfo,
    options: u32,
    _rusage: *mut (),
) -> AxResult<isize> {
    const WAITID_OPTIONS: u32 = WNOHANG | WUNTRACED | WEXITED | WCONTINUED | WNOWAIT;
    if options & !WAITID_OPTIONS != 0 {
        return Err(AxError::InvalidInput);
    }
    let options = WaitOptions::from_bits(options).ok_or(AxError::InvalidInput)?;
    if !options.intersects(WaitOptions::WEXITED | WaitOptions::WUNTRACED | WaitOptions::WCONTINUED)
    {
        return Err(AxError::InvalidInput);
    }
    let infop = infop.nullable().ok_or(AxError::BadAddress)?;

    let curr = current();
    let proc_data = &curr.as_thread().proc_data;
    let proc = &proc_data.proc;
    let pid = match idtype {
        P_ALL => WaitPid::Any,
        P_PID if id != 0 => WaitPid::Pid(id as _),
        P_PGID => WaitPid::Pgid(if id == 0 {
            proc.group().pgid()
        } else {
            id as _
        }),
        P_PID | P_PIDFD => return Err(AxError::InvalidInput),
        _ => return Err(AxError::InvalidInput),
    };

    let write_info = |pid: Pid, code: i32, status: i32| -> AxResult<()> {
        let mut info: siginfo = unsafe { core::mem::zeroed() };
        unsafe {
            let fields = &mut info.__bindgen_anon_1.__bindgen_anon_1;
            fields.si_signo = SIGCHLD as i32;
            fields.si_errno = 0;
            fields.si_code = code;
            fields._sifields._sigchld = linux_raw_sys::general::__sifields__bindgen_ty_4 {
                _pid: pid as _,
                _uid: 0,
                _status: status,
                _utime: 0,
                _stime: 0,
            };
        }
        infop.vm_write(info)?;
        Ok(())
    };

    let check_children = || {
        let children = pid.children(proc)?;
        if options.contains(WaitOptions::WEXITED)
            && let Some(child) = children.iter().find(|child| child.is_zombie())
        {
            let wait_status = child.exit_code();
            let (code, status) = if wait_status & 0x7f == 0 {
                (CLD_EXITED as i32, (wait_status >> 8) & 0xff)
            } else {
                (CLD_KILLED as i32, wait_status & 0x7f)
            };
            let child_pid = child.pid();
            write_info(child_pid, code, status)?;
            if !options.contains(WaitOptions::WNOWAIT) {
                clear_zombie_signal_info(child_pid);
                child.free();
                release_pid(child_pid);
            }
            Ok(Some(0))
        } else {
            let status_event = children.iter().find_map(|child| {
                let data = crate::task::get_process_data(child.pid()).ok()?;
                let status = data.wait_status();
                let kind = status >> 8;
                let requested = match kind {
                    1 => options.contains(WaitOptions::WUNTRACED),
                    2 => options.contains(WaitOptions::WCONTINUED),
                    _ => false,
                };
                requested.then_some((child.pid(), data, status))
            });
            if let Some((pid, data, status)) = status_event {
                let kind = status >> 8;
                let signal = (status & 0xff) as i32;
                let code = if kind == 1 {
                    CLD_STOPPED as i32
                } else {
                    CLD_CONTINUED as i32
                };
                write_info(pid, code, signal)?;
                if !options.contains(WaitOptions::WNOWAIT) {
                    data.consume_wait_status(status);
                }
                Ok(Some(0))
            } else if options.contains(WaitOptions::WNOHANG) {
                write_info(0, 0, 0)?;
                Ok(Some(0))
            } else {
                Ok(None)
            }
        }
    };

    let result = wait_for_child(&proc_data.child_exit_event, check_children);
    axtask::reap_exited_tasks();
    result
}
