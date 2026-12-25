//! Signal-driven I/O state belongs to the open description, not the fd table.

use alloc::sync::{Arc, Weak};
use core::sync::atomic::{AtomicBool, Ordering};

use axerrno::{AxError, AxResult};
use axtask::{WeakAxTaskRef, current};
use kspin::SpinNoPreempt;
use linux_raw_sys::general::*;
use starry_process::ProcessGroup;
use starry_signal::{SignalInfo, Signo};
use starry_vm::{VmMutPtr, VmPtr};

use crate::task::{
    AsThread, ProcessData, get_process_data, get_process_group, get_task,
    send_user_signal_to_process, send_user_signal_to_thread,
};

#[derive(Clone)]
enum Target {
    Thread(WeakAxTaskRef),
    Process(Weak<ProcessData>),
    Group(Weak<ProcessGroup>),
}

#[derive(Clone)]
struct Owner {
    target: Target,
    uid: u32,
    euid: u32,
}

impl Owner {
    fn new(target: Target) -> Self {
        let ids = current().as_thread().proc_data.credentials();
        Self {
            target,
            uid: ids.real_uid,
            euid: ids.effective_uid,
        }
    }

    fn permits(&self, target: &ProcessData) -> bool {
        let ids = target.credentials();
        self.euid == 0
            || [ids.real_uid, ids.saved_uid]
                .iter()
                .any(|&id| id == self.uid || id == self.euid)
    }

    fn deliver(&self, info: SignalInfo) {
        let send = |process: &ProcessData| {
            if self.permits(process) {
                let _ = send_user_signal_to_process(process.proc.pid(), Some(info.clone()));
            }
        };
        match &self.target {
            Target::Thread(task) => {
                if let Some(task) = task.upgrade()
                    && let Some(thread) = task.try_as_thread()
                    && self.permits(&thread.proc_data)
                {
                    let _ = send_user_signal_to_thread(
                        Some(thread.proc_data.proc.pid()),
                        thread.tid(),
                        Some(info),
                    );
                }
            }
            Target::Process(process) => {
                if let Some(process) = process.upgrade() {
                    send(&process);
                }
            }
            Target::Group(group) => {
                if let Some(group) = group.upgrade() {
                    for member in group.processes() {
                        if let Ok(process) = get_process_data(member.pid()) {
                            send(&process);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Default)]
struct State {
    owner: Option<Owner>,
    signal: Option<Signo>,
    async_fd: Option<i32>,
}

#[derive(Default)]
pub(crate) struct IoSignals(SpinNoPreempt<State>, AtomicBool);

impl IoSignals {
    fn set_owner(&self, owner: f_owner_ex) -> AxResult {
        let kind = owner.type_ as u32;
        if !matches!(kind, F_OWNER_TID | F_OWNER_PID | F_OWNER_PGRP) {
            return Err(AxError::InvalidInput);
        }
        let pid = u32::try_from(owner.pid).map_err(|_| AxError::NoSuchProcess)?;
        let owner = if pid == 0 {
            None
        } else {
            Some(Owner::new(match kind {
                F_OWNER_TID => Target::Thread(Arc::downgrade(&get_task(pid)?)),
                F_OWNER_PID => Target::Process(Arc::downgrade(&get_process_data(pid)?)),
                _ => Target::Group(Arc::downgrade(&get_process_group(pid)?)),
            }))
        };
        self.0.lock().owner = owner;
        Ok(())
    }

    fn owner(&self) -> f_owner_ex {
        let owner = self.0.lock().owner.clone();
        let (kind, pid) = match owner.map(|o| o.target) {
            None => (F_OWNER_TID, 0),
            Some(Target::Thread(t)) => {
                (F_OWNER_TID, t.upgrade().map_or(0, |t| t.as_thread().tid()))
            }
            Some(Target::Process(p)) => (F_OWNER_PID, p.upgrade().map_or(0, |p| p.proc.pid())),
            Some(Target::Group(g)) => (F_OWNER_PGRP, g.upgrade().map_or(0, |g| g.pgid())),
        };
        f_owner_ex {
            type_: kind as _,
            pid: pid as _,
        }
    }

    pub(crate) fn fcntl(&self, cmd: u32, arg: usize) -> AxResult<isize> {
        match cmd {
            F_GETOWN => {
                let owner = self.owner();
                let pid = if owner.type_ as u32 == F_OWNER_PGRP {
                    -owner.pid
                } else {
                    owner.pid
                };
                return Ok(pid as isize);
            }
            F_SETOWN => {
                let id = arg as i32;
                self.set_owner(f_owner_ex {
                    type_: (if id < 0 { F_OWNER_PGRP } else { F_OWNER_PID }) as _,
                    pid: id.checked_abs().ok_or(AxError::InvalidInput)?,
                })?;
            }
            F_GETOWN_EX => (arg as *mut f_owner_ex).vm_write(self.owner())?,
            F_SETOWN_EX => {
                // SAFETY: both fields are integers, with no invalid bit patterns.
                let owner = unsafe { (arg as *const f_owner_ex).vm_read_uninit()?.assume_init() };
                self.set_owner(owner)?;
            }
            F_GETSIG => return Ok(self.0.lock().signal.map_or(0, |sig| sig as isize)),
            F_SETSIG => {
                let number = u8::try_from(arg as i32).map_err(|_| AxError::InvalidInput)?;
                self.0.lock().signal = if number == 0 {
                    None
                } else {
                    Some(Signo::from_repr(number).ok_or(AxError::InvalidInput)?)
                };
            }
            _ => return Err(AxError::InvalidInput),
        }
        Ok(0)
    }

    pub(crate) fn enable(&self, fd: Option<i32>) {
        let enabled = fd.is_some();
        self.0.lock().async_fd = fd;
        self.1.store(enabled, Ordering::Relaxed);
    }

    pub(crate) fn enabled(&self) -> bool {
        self.0.lock().async_fd.is_some()
    }

    pub(super) fn default_lease_owner(&self) {
        self.0.lock().owner.get_or_insert_with(|| {
            Owner::new(Target::Process(Arc::downgrade(
                &current().as_thread().proc_data,
            )))
        });
    }

    /// Lease breaks are independent of O_ASYNC. Never deliver while holding
    /// the state lock: a signal may wake a task changing its registration.
    #[inline(always)]
    pub(super) fn notify(&self, reason: u32, lease_fd: Option<i32>) {
        // The common case has O_ASYNC disabled and no lease break to deliver;
        // avoid even a call into the slow builder and its state lock.
        if lease_fd.is_none() && !self.1.load(Ordering::Relaxed) {
            return;
        }
        self.notify_slow(reason, lease_fd);
    }

    #[cold]
    #[inline(never)]
    fn notify_slow(&self, reason: u32, lease_fd: Option<i32>) {
        let (owner, signal, fd) = {
            let state = self.0.lock();
            let Some(fd) = lease_fd.or(state.async_fd) else {
                return;
            };
            let Some(owner) = state.owner.clone() else {
                return;
            };
            (owner, state.signal, fd)
        };
        let mut info = SignalInfo::new_kernel(signal.unwrap_or(Signo::SIGIO));
        if signal.is_some() {
            info.set_code(reason as _);
            let band = match reason {
                POLL_IN => POLLIN | POLLRDNORM,
                POLL_OUT => POLLOUT | POLLWRNORM | POLLWRBAND,
                POLL_MSG => POLLIN | POLLRDNORM | POLLMSG,
                POLL_HUP => POLLHUP | POLLERR,
                _ => POLLERR,
            };
            info.0
                .__bindgen_anon_1
                .__bindgen_anon_1
                ._sifields
                ._sigpoll
                ._band = band as _;
            info.0
                .__bindgen_anon_1
                .__bindgen_anon_1
                ._sifields
                ._sigpoll
                ._fd = fd;
        }
        owner.deliver(info);
    }
}
