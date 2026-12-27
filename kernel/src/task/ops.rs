// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{
    sync::{Arc, Weak},
    vec::Vec,
};
use core::{
    ffi::c_long,
    sync::atomic::{AtomicU64, Ordering},
};

use axerrno::{AxError, AxResult};
use axtask::{AxTaskRef, TaskInner, WeakAxTaskRef, current};
use bytemuck::AnyBitPattern;
use linux_raw_sys::general::{FUTEX_OWNER_DIED, FUTEX_TID_MASK, FUTEX_WAITERS, ROBUST_LIST_LIMIT};
use spin::{Mutex, RwLock};
use starry_process::{Pid, ProcessGroup, Session, init_proc};
use starry_signal::{SignalInfo, SignalSet, Signo};
use starry_vm::{VmMutPtr, VmPtr};
use weak_map::WeakMap;

use super::{
    AsThread, FutexKey, ProcessData, Thread, TimerState, futex_table_for, send_signal_thread_inner,
    send_signal_to_process, send_signal_to_thread,
};
use crate::mm::with_writable_futex;

static TASK_TABLE: RwLock<WeakMap<Pid, WeakAxTaskRef>> = RwLock::new(WeakMap::new());

static PROCESS_TABLE: RwLock<WeakMap<Pid, Weak<ProcessData>>> = RwLock::new(WeakMap::new());

static PROCESS_GROUP_TABLE: RwLock<WeakMap<Pid, Weak<ProcessGroup>>> = RwLock::new(WeakMap::new());

static SESSION_TABLE: RwLock<WeakMap<Pid, Weak<Session>>> = RwLock::new(WeakMap::new());

/// Maximum user-visible PID/TID value, also reported as `/proc/sys/kernel/pid_max`.
pub const PID_MAX: Pid = 32768;

// User-visible TIDs also serve as futex owner IDs.
const _: () = assert!(PID_MAX <= FUTEX_TID_MASK);

const PID_WORDS: usize = PID_MAX as usize / 64 + 1;
const FIRST_PID: Pid = 2;

// PID 1 belongs to init and is never allocated from this range.
static PID_USED: [AtomicU64; PID_WORDS] = [const { AtomicU64::new(0) }; PID_WORDS];

struct PidAllocator {
    next: Pid,
}

impl PidAllocator {
    const fn new() -> Self {
        Self { next: FIRST_PID }
    }

    fn allocate(&mut self) -> Option<Pid> {
        // PID numbers are reused after exit/reap, but never while a live task,
        // process, process group, or session still refers to the number.
        for _ in FIRST_PID..=PID_MAX {
            let pid = self.next;
            self.next = if pid == PID_MAX { FIRST_PID } else { pid + 1 };
            let word = &PID_USED[pid as usize / 64];
            let mask = 1u64 << (pid % 64);
            if word.load(Ordering::Acquire) & mask != 0 || pid_has_live_reference(pid) {
                continue;
            }
            if word.fetch_or(mask, Ordering::AcqRel) & mask == 0 {
                return Some(pid);
            }
        }
        None
    }
}

static PID_ALLOCATOR: Mutex<PidAllocator> = Mutex::new(PidAllocator::new());

fn pid_has_live_reference(pid: Pid) -> bool {
    if TASK_TABLE.read().get(&pid).is_some() {
        return true;
    }
    if PROCESS_TABLE.read().get(&pid).is_some() {
        return true;
    }
    if PROCESS_GROUP_TABLE.read().get(&pid).is_some() {
        return true;
    }
    SESSION_TABLE.read().get(&pid).is_some()
}

pub(crate) fn alloc_tid() -> AxResult<Pid> {
    PID_ALLOCATOR.lock().allocate().ok_or(AxError::WouldBlock)
}

pub(crate) fn release_pid(pid: Pid) {
    if (FIRST_PID..=PID_MAX).contains(&pid) {
        let word = &PID_USED[pid as usize / 64];
        let mask = 1u64 << (pid % 64);
        word.fetch_and(!mask, Ordering::AcqRel);
    }
}

/// Cleanup expired entries in the task tables.
///
/// This function is intended to be used during memory leak analysis to remove
/// possible noise caused by expired entries in the [`WeakMap`].
#[cfg(feature = "memtrack")]
pub fn cleanup_task_tables() {
    TASK_TABLE.write().cleanup();
    PROCESS_TABLE.write().cleanup();
    PROCESS_GROUP_TABLE.write().cleanup();
    SESSION_TABLE.write().cleanup();
}

/// Add the task, the thread and possibly its process, process group and session
/// to the corresponding tables.
pub fn add_task_to_table(task: &AxTaskRef) {
    let tid = task.as_thread().tid();

    let mut task_table = TASK_TABLE.write();
    task_table.insert(tid, task);

    let proc_data = &task.as_thread().proc_data;
    let proc = &proc_data.proc;
    let pid = proc.pid();
    let mut proc_table = PROCESS_TABLE.write();
    if proc_table.contains_key(&pid) {
        return;
    }
    proc_table.insert(pid, proc_data);

    // A forked process inherits its parent's live process group and session;
    // that group was registered when its current leader was added (or when
    // setpgid/setsid changed it), so only new leaders need registration here.
    if proc.parent().is_none() {
        register_process_group(&proc.group());
    }
}

pub(crate) fn register_process_group(pg: &Arc<ProcessGroup>) {
    PROCESS_GROUP_TABLE.write().insert(pg.pgid(), pg);
    let session = pg.session();
    SESSION_TABLE.write().insert(session.sid(), &session);
}

/// Lists all tasks.
pub fn tasks() -> Vec<AxTaskRef> {
    TASK_TABLE.read().values().collect()
}

/// Finds the task with the given TID.
pub fn get_task(tid: Pid) -> AxResult<AxTaskRef> {
    if tid == 0 {
        return Ok(current().clone());
    }
    TASK_TABLE.read().get(&tid).ok_or(AxError::NoSuchProcess)
}

/// Lists all processes.
pub fn processes() -> Vec<Arc<ProcessData>> {
    PROCESS_TABLE.read().values().collect()
}

/// Finds the process with the given PID.
pub fn get_process_data(pid: Pid) -> AxResult<Arc<ProcessData>> {
    if pid == 0 {
        return Ok(current().as_thread().proc_data.clone());
    }
    PROCESS_TABLE.read().get(&pid).ok_or(AxError::NoSuchProcess)
}

/// Finds the process group with the given PGID.
pub fn get_process_group(pgid: Pid) -> AxResult<Arc<ProcessGroup>> {
    let group = PROCESS_GROUP_TABLE
        .read()
        .get(&pgid)
        .ok_or(AxError::NoSuchProcess)?;
    if group.is_empty() {
        return Err(AxError::NoSuchProcess);
    }
    Ok(group)
}

/// Poll the timer.
pub fn poll_timer(task: &TaskInner) {
    if let Some(thr) = task.try_as_thread() {
        // Disarmed timers may leave stale alarm entries behind; do not let
        // them sample time accounting or disturb a deferred trap span.
        if thr.has_active_itimers() {
            update_timer(task, thr, None);
        }
    }
}

/// Sets the timer state.
pub fn set_timer_state(task: &TaskInner, state: TimerState) {
    if let Some(thr) = task.try_as_thread() {
        update_timer(task, thr, Some(state));
    }
}

/// Sets the timer state for the current thread without re-fetching its task data.
#[inline(always)]
pub(crate) fn set_thread_timer_state(task: &TaskInner, thr: &Thread, state: TimerState) {
    update_timer(task, thr, Some(state));
}

/// Charges the deferred kernel span and the following user span at trap entry.
#[inline(always)]
pub(crate) fn set_thread_timer_state_deferred(
    task: &TaskInner,
    thr: &Thread,
    user_end_tick: usize,
) {
    let mut expired = SignalSet::default();
    thr.account_time_deferred(user_end_tick, &mut expired);

    // Signal delivery can wake tasks; do not hold the time lock across it.
    super::posix::poll_cpu(thr);
    if !expired.is_empty() {
        deliver_timer_signals(task, thr, expired);
    }
}

/// Hot-path user-to-kernel accounting around a user-space trap.
#[inline(always)]
pub(crate) fn account_kernel_entry(task: &TaskInner, thr: &Thread) {
    if !super::posix::has_cpu_timers(thr)
        && let Some(user) = thr.time.charge_user_fast()
    {
        thr.proc_data.cpu.add_user(user);
        return;
    }
    update_timer(task, thr, Some(TimerState::Kernel));
}

/// Hot-path kernel-to-user accounting before re-entering user space.
#[inline(always)]
pub(crate) fn account_user_return(task: &TaskInner, thr: &Thread) {
    if !super::posix::has_cpu_timers(thr)
        && let Some(system) = thr.time.charge_system_fast()
    {
        thr.proc_data.cpu.add_system(system);
        return;
    }
    update_timer(task, thr, Some(TimerState::User));
}

#[inline(always)]
fn update_timer(task: &TaskInner, thr: &Thread, state: Option<TimerState>) {
    let mut expired = SignalSet::default();
    thr.account_time(state, &mut expired);

    // Signal delivery can wake tasks; do not hold the time lock across it.
    super::posix::poll_cpu(thr);
    if !expired.is_empty() {
        deliver_timer_signals(task, thr, expired);
    }
}

#[cold]
fn deliver_timer_signals(task: &TaskInner, thr: &Thread, mut expired: SignalSet) {
    let all = !SignalSet::default();
    while let Some(signo) = expired.dequeue(&all) {
        send_signal_thread_inner(task, thr, SignalInfo::new_kernel(signo));
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, AnyBitPattern)]
pub struct RobustList {
    pub next: *mut RobustList,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, AnyBitPattern)]
pub struct RobustListHead {
    pub list: RobustList,
    pub futex_offset: c_long,
    pub list_op_pending: *mut RobustList,
}

fn handle_futex_death(entry: *mut RobustList, offset: i64, pending: bool) -> AxResult<()> {
    // The low pointer bit denotes a PI futex. PI operations are not supported.
    if entry.addr() & 1 != 0 {
        return Ok(());
    }
    let address = entry
        .addr()
        .checked_add_signed(offset as isize)
        .ok_or(AxError::InvalidInput)?;
    let tid = current().as_thread().tid();
    let wake = with_writable_futex(address, |word| {
        match word.fetch_update(Ordering::AcqRel, Ordering::Acquire, |value| {
            (value & FUTEX_TID_MASK == tid).then_some((value & FUTEX_WAITERS) | FUTEX_OWNER_DIED)
        }) {
            Ok(previous) => previous & FUTEX_WAITERS != 0,
            // Died after unlocking, but before issuing the wake.
            Err(value) => pending && value & FUTEX_TID_MASK == 0,
        }
    })?;
    if wake {
        let key = FutexKey::new_current(address);
        if let Some(futex) = futex_table_for(&key).get(&key) {
            futex.wake(1, u32::MAX);
        }
    }
    Ok(())
}

pub fn exit_robust_list(head: *const RobustListHead) -> AxResult<()> {
    // Reference: https://elixir.bootlin.com/linux/v6.13.6/source/kernel/futex/core.c#L777

    let end_ptr = unsafe { &raw const (*head).list };
    let head = head.vm_read()?;
    let mut entry = head.list.next;
    let offset = head.futex_offset;
    let pending = head.list_op_pending;

    for _ in 0..ROBUST_LIST_LIMIT {
        let node = entry.map_addr(|addr| addr & !1);
        if core::ptr::eq(node, end_ptr) {
            break;
        }
        let next_entry = node.vm_read()?.next;
        if node.addr() != (pending.addr() & !1) {
            handle_futex_death(entry, offset, false)?;
        }
        entry = next_entry;
        axtask::yield_now();
    }
    if !pending.is_null() {
        handle_futex_death(pending, offset, true)?;
    }

    Ok(())
}

pub fn do_exit(exit_code: i32, group_exit: bool) {
    let curr = current();
    let thr = curr.as_thread();

    info!("{} exit with code: {}", curr.id_name(), exit_code);

    // Publish owner death before clearing the thread ID and waking joiners.
    let head = thr.robust_list_head() as *const RobustListHead;
    if !head.is_null() {
        // Linux ignores faults while walking the robust list at exit. In
        // particular, a detached musl thread may unmap its own stack before
        // issuing exit, so EFAULT here is expected and must stay silent.
        let _ = exit_robust_list(head);
    }

    let clear_child_tid = thr.clear_child_tid() as *mut u32;
    if clear_child_tid.vm_write(0).is_ok() {
        let key = FutexKey::new_current(clear_child_tid as usize);
        let table = futex_table_for(&key);
        let guard = table.get(&key);
        if let Some(futex) = guard {
            futex.wake(1, u32::MAX);
        }
    }

    // Release this task's descriptors before making process exit visible to waiters.
    if let Some(files) = thr.take_fd_table() {
        super::recycle_fd_table(files);
    }

    let process = &thr.proc_data.proc;
    // Let a live fork child make progress before parent exit becomes visible
    // to its waiter. This preserves daemon-style startup ordering without
    // delaying every fork (independent of whether the child is CPU-bound).
    if process.children().iter().any(|child| !child.is_zombie()) {
        axtask::yield_now();
    }
    if !super::posix::has_cpu_timers(thr)
        && let Some(system) = thr.charge_system_fast()
    {
        thr.proc_data.cpu.add_system(system);
    } else {
        set_timer_state(&curr, TimerState::None);
    }
    if process.exit_thread(thr.tid(), exit_code) {
        super::posix::clear(&thr.proc_data);
        crate::file::locks::release_process_locks(process.pid());
        crate::syscall::acct::account_exit(&thr.proc_data);
        crate::syscall::clear_proc_sem(process.pid());
        let children = process.children();
        if !process.is_init() {
            super::record_zombie_signal_info(
                process.pid(),
                thr.proc_data.credentials(),
                process.group().session().sid(),
            );
        }
        let (parent, adopted_zombie) = process.exit();
        for child in children {
            for tid in child.threads() {
                let Ok(task) = get_task(tid) else {
                    continue;
                };
                let Some(thr) = task.try_as_thread() else {
                    continue;
                };
                let signal = thr.pdeath_signal();
                if signal == 0 {
                    continue;
                }
                if let Some(signo) = Signo::from_repr(signal as u8) {
                    let _ =
                        send_signal_to_process(child.pid(), Some(SignalInfo::new_kernel(signo)));
                }
            }
        }
        let notify = |pid, signal: Option<Signo>| {
            if let Some(signo) = signal {
                let _ = send_signal_to_process(pid, Some(SignalInfo::new_kernel(signo)));
            }
            if let Ok(data) = get_process_data(pid) {
                data.child_exit_event.wake();
            }
        };
        if let Some(parent) = parent {
            notify(parent.pid(), thr.proc_data.exit_signal);
        }
        if adopted_zombie {
            notify(init_proc().pid(), Some(Signo::SIGCHLD));
        }
        thr.proc_data.exit_event.wake();

        crate::syscall::SHM_MANAGER
            .lock()
            .clear_proc_shm(process.pid());
    }

    if group_exit && !process.is_group_exited() {
        process.group_exit();
        let sig = SignalInfo::new_kernel(Signo::SIGKILL);
        for tid in process.threads() {
            let _ = send_signal_to_thread(None, tid, Some(sig.clone()));
        }
    }
    // Publish exit before waking pidfd pollers so the wake cannot be lost.
    thr.set_exit();
    thr.exit_event.wake();
}
