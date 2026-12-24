use alloc::collections::BTreeMap;
use core::sync::atomic::{AtomicBool, Ordering};

use axerrno::{AxError, AxResult};
use axhal::{asm::user_copy, uspace::UserContext};
use axtask::{TaskInner, current};
use linux_raw_sys::general::CAP_KILL;
use spin::RwLock;
use starry_process::Pid;
use starry_signal::{
    DefaultSignalAction, SignalDisposition, SignalInfo, SignalOSAction, SignalSet, Signo,
};

use super::{
    AsThread, CredentialIds, ProcessData, Thread, do_exit, get_process_data, get_process_group,
    get_task,
};
use crate::mm::{access_user_memory, check_access};

#[derive(Clone, Copy)]
struct ZombieSignalInfo {
    credentials: CredentialIds,
    session_id: Pid,
}

static ZOMBIE_SIGNAL_TABLE: RwLock<BTreeMap<Pid, ZombieSignalInfo>> = RwLock::new(BTreeMap::new());

/// Retains the signal-permission identity of an exited process until it is reaped.
pub fn record_zombie_signal_info(pid: Pid, credentials: CredentialIds, session_id: Pid) {
    ZOMBIE_SIGNAL_TABLE.write().insert(
        pid,
        ZombieSignalInfo {
            credentials,
            session_id,
        },
    );
}

/// Drops the retained zombie identity once the process is reaped.
pub fn clear_zombie_signal_info(pid: Pid) {
    ZOMBIE_SIGNAL_TABLE.write().remove(&pid);
}

#[inline(always)]
pub fn check_signals(
    thr: &Thread,
    uctx: &mut UserContext,
    restore_blocked: Option<SignalSet>,
) -> bool {
    if !thr.signal.has_pending_hint() {
        return false;
    }

    let mut write_user = |addr: usize, buf: &[u8]| -> bool {
        if check_access(addr, buf.len()).is_err() {
            return false;
        }
        let failed = unsafe { user_copy(addr as _, buf.as_ptr() as *const _, buf.len()) };
        if failed == 0 {
            return true;
        }
        let failed = access_user_memory(|| unsafe {
            user_copy(addr as _, buf.as_ptr() as *const _, buf.len())
        });
        failed == 0
    };

    let Some((signo, os_action)) = thr.signal.check_signals_signo(
        uctx,
        restore_blocked,
        |sig| super::posix::delivered(thr, sig),
        &mut write_user,
    ) else {
        return false;
    };

    match os_action {
        SignalOSAction::Terminate => {
            do_exit(signo as i32, true);
        }
        SignalOSAction::CoreDump => {
            // TODO: implement core dump
            do_exit(128 + signo as i32, true);
        }
        SignalOSAction::Stop => {
            let proc_data = &thr.proc_data;
            proc_data.stop(signo);
            // The stop signal itself interrupted the task. Clear that stale
            // wakeup before sleeping so it does not immediately undo the stop.
            current().clear_interrupt();
            proc_data.wait_until_resumed();
        }
        SignalOSAction::Continue => {
            // TODO: implement continue
        }
        SignalOSAction::Handler => {
            // do nothing
        }
    }
    true
}

impl Thread {
    /// Skip stale timer notifications and finalize overruns before user copy.
    pub(crate) fn dequeue_signal(&self, mask: &SignalSet) -> Option<SignalInfo> {
        loop {
            let mut sig = self.signal.dequeue_signal(mask)?;
            if super::posix::delivered(self, &mut sig) {
                return Some(sig);
            }
        }
    }
}

fn pending_signal_restart() -> Option<bool> {
    let curr = current();
    let thr = curr.as_thread();
    let pending = thr.signal.pending() & !thr.signal.blocked();
    let process = thr.signal.process();

    // Signal delivery dequeues the lowest-numbered pending signal first.
    for number in 1..=64 {
        let Some(signo) = Signo::from_repr(number) else {
            continue;
        };
        if pending.has(signo) && !process.signal_ignored(signo) {
            return Some(process.can_restart(signo));
        }
    }

    None
}

/// Returns whether the current task has a pending, unblocked signal to deliver.
pub fn has_deliverable_signal() -> bool {
    pending_signal_restart().is_some()
}

/// Returns whether the next deliverable signal requests restarting syscalls.
pub fn should_restart_syscall() -> bool {
    pending_signal_restart() == Some(true)
}

static BLOCK_NEXT_SIGNAL_CHECK: AtomicBool = AtomicBool::new(false);

pub fn block_next_signal() {
    BLOCK_NEXT_SIGNAL_CHECK.store(true, Ordering::Relaxed);
}

pub fn unblock_next_signal() -> bool {
    if !BLOCK_NEXT_SIGNAL_CHECK.load(Ordering::Relaxed) {
        return false;
    }
    BLOCK_NEXT_SIGNAL_CHECK.swap(false, Ordering::Relaxed)
}

pub fn with_blocked_signals<R>(
    blocked: Option<SignalSet>,
    f: impl FnOnce() -> AxResult<R>,
) -> AxResult<R> {
    let curr = current();
    let sig = &curr.as_thread().signal;

    let old_blocked = blocked.map(|set| sig.set_blocked(set));
    // Temporarily unblocking a signal that was already pending must interrupt
    // the call before it sleeps; returning to user mode clears task interrupt.
    let result = if blocked.is_some() && has_deliverable_signal() {
        Err(AxError::Interrupted)
    } else {
        f()
    };
    if let Some(old) = old_blocked {
        sig.set_blocked(old);
    }
    result
}

pub(super) fn send_signal_thread_inner(task: &TaskInner, thr: &Thread, sig: SignalInfo) {
    if thr.signal.send_signal(sig) {
        task.interrupt();
    }
}

fn check_user_signal_permission_creds(
    target_creds: CredentialIds,
    target_session: Pid,
    sig: Option<&SignalInfo>,
) -> AxResult<()> {
    let curr = current();
    let caller = &curr.as_thread().proc_data;
    let caller_creds = caller.credentials();
    if caller_creds.real_uid == target_creds.real_uid
        || caller_creds.real_uid == target_creds.saved_uid
        || caller_creds.effective_uid == target_creds.real_uid
        || caller_creds.effective_uid == target_creds.saved_uid
    {
        return Ok(());
    }

    if let Some(sig) = sig
        && sig.signo() == Signo::SIGCONT
        && caller.proc.group().session().sid() == target_session
    {
        return Ok(());
    }

    let caps = caller.capabilities();
    if caller_creds.effective_uid == 0 && caps.effective[0] & (1 << CAP_KILL) != 0 {
        return Ok(());
    }

    Err(AxError::OperationNotPermitted)
}

fn check_user_signal_permission(target: &ProcessData, sig: Option<&SignalInfo>) -> AxResult<()> {
    let curr = current();
    let caller = &curr.as_thread().proc_data;
    if core::ptr::eq(caller.as_ref(), target) {
        return Ok(());
    }
    check_user_signal_permission_creds(
        target.credentials(),
        target.proc.group().session().sid(),
        sig,
    )
}

/// Sends a signal to a thread.
pub fn send_signal_to_thread(tgid: Option<Pid>, tid: Pid, sig: Option<SignalInfo>) -> AxResult<()> {
    send_signal_to_thread_with_policy(tgid, tid, sig, false)
}

/// Sends a user-requested signal to a thread, protecting the global init
/// process from signals with a default fatal or stop action.
pub fn send_user_signal_to_thread(
    tgid: Option<Pid>,
    tid: Pid,
    sig: Option<SignalInfo>,
) -> AxResult<()> {
    send_signal_to_thread_with_policy(tgid, tid, sig, true)
}

fn send_signal_to_thread_with_policy(
    tgid: Option<Pid>,
    tid: Pid,
    sig: Option<SignalInfo>,
    protect_init: bool,
) -> AxResult<()> {
    let task = get_task(tid)?;
    let thread = task.try_as_thread().ok_or(AxError::OperationNotPermitted)?;
    if tgid.is_some_and(|tgid| thread.proc_data.proc.pid() != tgid) {
        return Err(AxError::NoSuchProcess);
    }

    if protect_init {
        check_user_signal_permission(&thread.proc_data, sig.as_ref())?;
    }
    if let Some(sig) = sig {
        if protect_init && should_ignore_init_signal(&thread.proc_data, &sig) {
            return Ok(());
        }
        info!("Send signal {:?} to thread {}", sig.signo(), tid);
        send_signal_thread_inner(&task, thread, sig);
    }

    Ok(())
}

/// Sends a signal to a process.
pub fn send_signal_to_process(pid: Pid, sig: Option<SignalInfo>) -> AxResult<()> {
    send_signal_to_process_with_policy(pid, sig, false)
}

/// Sends a user-requested signal to a process, protecting the global init
/// process from signals with a default fatal or stop action.
pub fn send_user_signal_to_process(pid: Pid, sig: Option<SignalInfo>) -> AxResult<()> {
    send_signal_to_process_with_policy(pid, sig, true)
}

fn deliver_signal_to_process(
    proc_data: &ProcessData,
    pid: Pid,
    sig: Option<SignalInfo>,
    protect_init: bool,
    self_send: bool,
) -> AxResult<()> {
    if protect_init && !self_send {
        check_user_signal_permission(proc_data, sig.as_ref())?;
    }
    let Some(sig) = sig else {
        return Ok(());
    };
    if protect_init && should_ignore_init_signal(proc_data, &sig) {
        return Ok(());
    }
    let signo = sig.signo();
    info!("Send signal {signo:?} to process {pid}");
    if signo == Signo::SIGCONT {
        proc_data.continue_process();
    }
    if self_send && proc_data.signal.thread_count() == 1 {
        // Avoid the process table and child scan, but preserve the exact wake
        // decision: an ignored or blocked signal must not interrupt, while an
        // unblocked self signal must still mark the current task interrupted
        // so a syscall that blocks after the enqueue observes it.
        if proc_data.signal.enqueue_signal_nowake(sig).is_none() {
            return Ok(());
        }
        let curr = current();
        if !curr.as_thread().signal.signal_blocked(signo) {
            curr.interrupt();
        }
        return Ok(());
    }
    if let Some(tid) = proc_data.signal.send_signal(sig) {
        let curr = current();
        if tid == curr.as_thread().tid() {
            curr.interrupt();
        } else if let Ok(task) = get_task(tid) {
            task.interrupt();
        }
    }

    Ok(())
}

fn send_signal_to_process_with_policy(
    pid: Pid,
    sig: Option<SignalInfo>,
    protect_init: bool,
) -> AxResult<()> {
    let curr = current();
    {
        let thr = curr.as_thread();
        if pid == thr.proc_data.proc.pid() {
            return deliver_signal_to_process(&thr.proc_data, pid, sig, protect_init, true);
        }
    }
    let proc_data = match get_process_data(pid) {
        Ok(data) if !data.proc.is_reaped() => data,
        Ok(_) => return Err(AxError::NoSuchProcess),
        Err(error) => {
            // ProcessData is released when the last task exits, but the PID
            // stays valid until the zombie is reaped by wait.
            let Some(info) = ZOMBIE_SIGNAL_TABLE.read().get(&pid).copied() else {
                return Err(error);
            };
            if protect_init {
                check_user_signal_permission_creds(
                    info.credentials,
                    info.session_id,
                    sig.as_ref(),
                )?;
            }
            return Ok(());
        }
    };
    deliver_signal_to_process(&proc_data, pid, sig, protect_init, false)
}

/// Sends a user-requested signal to a process group, protecting the global
/// init process from signals with a default fatal or stop action.
pub fn send_user_signal_to_process_group(pgid: Pid, sig: Option<SignalInfo>) -> AxResult<()> {
    let pg = get_process_group(pgid)?;

    if let Some(sig) = sig {
        info!("Send signal {:?} to process group {}", sig.signo(), pgid);
        // A member may exit after the group snapshot. One successful delivery
        // suffices for kill(2), but every remaining member must be attempted.
        let mut result = Err(AxError::NoSuchProcess);
        for proc in pg.processes() {
            match send_signal_to_process_with_policy(proc.pid(), Some(sig.clone()), true) {
                Ok(()) => result = Ok(()),
                Err(AxError::NoSuchProcess) => {}
                Err(err) if result.is_err() => result = Err(err),
                Err(_) => {}
            }
        }
        return result;
    }

    Ok(())
}

fn should_ignore_init_signal(proc_data: &ProcessData, sig: &SignalInfo) -> bool {
    if !proc_data.proc.is_init() {
        return false;
    }

    let signo = sig.signo();
    if matches!(signo, Signo::SIGKILL | Signo::SIGSTOP) {
        return true;
    }

    matches!(
        signo.default_action(),
        DefaultSignalAction::Terminate | DefaultSignalAction::CoreDump | DefaultSignalAction::Stop
    ) && matches!(
        &proc_data.signal.actions.lock()[signo].disposition,
        SignalDisposition::Default
    )
}

/// Sends a fatal signal to the current process.
pub fn raise_signal_fatal(sig: SignalInfo) -> AxResult<()> {
    let curr = current();
    let proc_data = &curr.as_thread().proc_data;

    let signo = sig.signo();
    info!("Send fatal signal {signo:?} to the current process");
    if let Some(tid) = proc_data.signal.send_signal(sig)
        && let Ok(task) = get_task(tid)
    {
        task.interrupt();
    } else {
        // No task wants to handle the signal, abort the task
        do_exit(signo as i32, true);
    }

    Ok(())
}
