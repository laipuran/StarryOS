use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};
use core::{
    fmt::Write as _,
    future::poll_fn,
    sync::atomic::{AtomicI32, Ordering},
    task::{Poll, Waker},
};

use axerrno::{AxError, AxResult, LinuxError};
use axhal::time::{monotonic_time_nanos, wall_time};
use axsync::Mutex;
use axtask::{
    current,
    future::{block_on, interruptible, timeout_at},
};
use bytemuck::AnyBitPattern;
use linux_raw_sys::{
    ctypes::{c_short, c_ulong, c_ushort},
    general::*,
};
use starry_process::Pid;
use starry_vm::{vm_load, vm_write_slice};

use super::{IPC_CREAT, IPC_EXCL, IPC_INFO, IPC_PRIVATE, IPC_RMID, IPC_SET, IPC_STAT, IpcPerm};
use crate::{
    mm::{UserConstPtr, UserPtr},
    syscall::{sys_getegid, sys_geteuid},
    task::AsThread,
    time::TimeValueLike,
};

const SEM_IPC_NOWAIT: i32 = 0o4000;
const SEM_UNDO: i32 = 0x1000;
const GETPID: i32 = 11;
const GETVAL: i32 = 12;
const GETALL: i32 = 13;
const GETNCNT: i32 = 14;
const GETZCNT: i32 = 15;
const SETVAL: i32 = 16;
const SETALL: i32 = 17;
const SEM_STAT: i32 = 18;
const SEM_INFO: i32 = 19;
const SEM_STAT_ANY: i32 = 20;
const SEMOPM: usize = 500;
const SEMMSL: i32 = 32000;
const SEMMNS: i32 = 1024000000;
const SEMMNI: i32 = 32000;
const SEMVMX: i32 = 32767;
const SEMAEM: i32 = SEMVMX;
const SEMUME: i32 = SEMOPM as i32;
const SEMMNU: i32 = SEMMNS;
const SEMMAP: i32 = SEMMNS;
const SEMUSZ: i32 = 20;
const IPC_READ: u32 = 0o444;
const IPC_WRITE: u32 = 0o222;
const IPC_MODE_MASK: u32 = 0o777;

#[repr(C)]
#[derive(Clone, Copy, AnyBitPattern)]
struct Sembuf {
    sem_num: c_ushort,
    sem_op: c_short,
    sem_flg: c_short,
}

#[repr(C)]
struct Seminfo {
    semmap: i32,
    semmni: i32,
    semmns: i32,
    semmnu: i32,
    semmsl: i32,
    semopm: i32,
    semume: i32,
    semusz: i32,
    semvmx: i32,
    semaem: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemidDs {
    sem_perm: IpcPerm,
    sem_otime: __kernel_time_t,
    sem_ctime: __kernel_time_t,
    sem_nsems: c_ulong,
    _unused3: c_ulong,
    _unused4: c_ulong,
}

impl SemidDs {
    fn new(key: i32, nsems: usize, mode: u32, uid: u32, gid: u32) -> Self {
        Self {
            sem_perm: IpcPerm {
                key,
                uid,
                gid,
                cuid: uid,
                cgid: gid,
                mode,
                seq: 0,
                pad: 0,
                unused0: 0,
                unused1: 0,
            },
            sem_otime: 0,
            sem_ctime: monotonic_time_nanos() as __kernel_time_t,
            sem_nsems: nsems as c_ulong,
            _unused3: 0,
            _unused4: 0,
        }
    }
}

fn has_ipc_access(perm: &IpcPerm, uid: u32, gid: u32, requested: u32) -> bool {
    if uid == 0 {
        return true;
    }
    let requested_mode = ((requested >> 6) | (requested >> 3) | requested) & 0o7;
    let mut granted_mode = perm.mode;
    if perm.uid == uid || perm.cuid == uid {
        granted_mode >>= 6;
    } else if perm.gid == gid || perm.cgid == gid {
        granted_mode >>= 3;
    }
    requested_mode & !granted_mode & 0o7 == 0
}

fn is_ipc_owner(perm: &IpcPerm, uid: u32) -> bool {
    uid == 0 || perm.uid == uid || perm.cuid == uid
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WaitKind {
    Increase,
    Zero,
}

struct SemWaiter {
    id: u64,
    waker: Waker,
    sem_num: usize,
    kind: WaitKind,
}

struct SemWaitState {
    next_id: u64,
    waiters: Vec<SemWaiter>,
}

struct SemWaitQueue {
    state: Mutex<SemWaitState>,
}

impl SemWaitQueue {
    fn new() -> Self {
        Self {
            state: Mutex::new(SemWaitState {
                next_id: 1,
                waiters: Vec::new(),
            }),
        }
    }

    fn register(
        &self,
        existing: Option<u64>,
        waker: &Waker,
        sem_num: usize,
        kind: WaitKind,
    ) -> u64 {
        let mut state = self.state.lock();
        let id = existing.unwrap_or_else(|| {
            let id = state.next_id;
            state.next_id += 1;
            id
        });
        if let Some(waiter) = state.waiters.iter_mut().find(|waiter| waiter.id == id) {
            waiter.waker = waker.clone();
            waiter.sem_num = sem_num;
            waiter.kind = kind;
        } else {
            state.waiters.push(SemWaiter {
                id,
                waker: waker.clone(),
                sem_num,
                kind,
            });
        }
        id
    }

    fn remove(&self, id: u64) {
        self.state.lock().waiters.retain(|waiter| waiter.id != id);
    }

    fn count(&self, sem_num: usize, kind: WaitKind) -> usize {
        self.state
            .lock()
            .waiters
            .iter()
            .filter(|waiter| waiter.sem_num == sem_num && waiter.kind == kind)
            .count()
    }

    fn wake(&self) {
        let wakers: Vec<Waker> = {
            let mut state = self.state.lock();
            state.waiters.drain(..).map(|waiter| waiter.waker).collect()
        };
        for waker in wakers {
            waker.wake();
        }
    }
}

struct WaitGuard {
    queue: Option<Arc<SemWaitQueue>>,
    id: Option<u64>,
}

impl WaitGuard {
    fn new() -> Self {
        Self {
            queue: None,
            id: None,
        }
    }

    fn register(
        &mut self,
        queue: &Arc<SemWaitQueue>,
        waker: &Waker,
        sem_num: usize,
        kind: WaitKind,
    ) {
        let same_queue = self
            .queue
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, queue));
        let existing = if same_queue { self.id } else { None };
        let id = queue.register(existing, waker, sem_num, kind);
        if !same_queue {
            if let (Some(old_queue), Some(old_id)) = (&self.queue, self.id) {
                old_queue.remove(old_id);
            }
            self.queue = Some(queue.clone());
        }
        self.id = Some(id);
    }
}

impl Drop for WaitGuard {
    fn drop(&mut self) {
        if let (Some(queue), Some(id)) = (&self.queue, self.id) {
            queue.remove(id);
        }
    }
}

struct SemaphoreSet {
    key: i32,
    ds: SemidDs,
    values: Vec<u16>,
    sem_pids: Vec<u32>,
    waiters: Arc<SemWaitQueue>,
}

impl SemaphoreSet {
    fn new(key: i32, nsems: usize, mode: u32, uid: u32, gid: u32) -> Self {
        Self {
            key,
            ds: SemidDs::new(key, nsems, mode, uid, gid),
            values: alloc::vec![0; nsems],
            sem_pids: alloc::vec![0; nsems],
            waiters: Arc::new(SemWaitQueue::new()),
        }
    }
}

struct SemManager {
    sets: BTreeMap<i32, SemaphoreSet>,
    undo: BTreeMap<Pid, BTreeMap<i32, BTreeMap<u16, i32>>>,
}

impl SemManager {
    const fn new() -> Self {
        Self {
            sets: BTreeMap::new(),
            undo: BTreeMap::new(),
        }
    }
}

enum Attempt {
    Done {
        waiters: Arc<SemWaitQueue>,
    },
    Wait {
        waiters: Arc<SemWaitQueue>,
        sem_num: usize,
        kind: WaitKind,
    },
}

static NEXT_SEMID: AtomicI32 = AtomicI32::new(0);
static SEM_MANAGER: Mutex<SemManager> = Mutex::new(SemManager::new());

fn current_pid() -> Pid {
    current().as_thread().proc_data.proc.pid()
}

fn attempt_semop(
    manager: &mut SemManager,
    semid: i32,
    sops: &[Sembuf],
    pid: Pid,
    uid: u32,
    gid: u32,
    waiting: bool,
) -> AxResult<Attempt> {
    let SemManager { sets, undo } = manager;
    let (new_values, waiters) = {
        let Some(set) = sets.get(&semid) else {
            return Err(if waiting {
                AxError::from(LinuxError::EIDRM)
            } else {
                AxError::InvalidInput
            });
        };
        let modify = sops.iter().any(|op| op.sem_op != 0);
        if !has_ipc_access(
            &set.ds.sem_perm,
            uid,
            gid,
            if modify { IPC_WRITE } else { IPC_READ },
        ) {
            return Err(AxError::from(LinuxError::EACCES));
        }
        for op in sops {
            if op.sem_num as usize >= set.values.len() {
                return Err(AxError::from(LinuxError::EFBIG));
            }
        }

        let mut values = set.values.clone();
        for op in sops {
            let index = op.sem_num as usize;
            let delta = op.sem_op as i32;
            let current = values[index] as i32;
            if delta > 0 {
                let next = current + delta;
                if next > SEMVMX {
                    return Err(AxError::from(LinuxError::ERANGE));
                }
                values[index] = next as u16;
            } else if delta < 0 {
                let next = current + delta;
                if next < 0 {
                    if (op.sem_flg as i32) & SEM_IPC_NOWAIT != 0 {
                        return Err(AxError::from(LinuxError::EAGAIN));
                    }
                    return Ok(Attempt::Wait {
                        waiters: set.waiters.clone(),
                        sem_num: index,
                        kind: WaitKind::Increase,
                    });
                }
                values[index] = next as u16;
            } else if current != 0 {
                if (op.sem_flg as i32) & SEM_IPC_NOWAIT != 0 {
                    return Err(AxError::from(LinuxError::EAGAIN));
                }
                return Ok(Attempt::Wait {
                    waiters: set.waiters.clone(),
                    sem_num: index,
                    kind: WaitKind::Zero,
                });
            }
        }
        (values, set.waiters.clone())
    };

    let set = sets.get_mut(&semid).expect("semaphore set disappeared");
    set.values = new_values;
    set.ds.sem_otime = monotonic_time_nanos() as __kernel_time_t;
    for op in sops {
        set.sem_pids[op.sem_num as usize] = pid;
    }
    for op in sops {
        if (op.sem_flg as i32) & SEM_UNDO != 0 && op.sem_op != 0 {
            let sem_undo = undo
                .entry(pid)
                .or_default()
                .entry(semid)
                .or_default()
                .entry(op.sem_num)
                .or_insert(0);
            *sem_undo = sem_undo.saturating_add(-(op.sem_op as i32));
        }
    }
    Ok(Attempt::Done { waiters })
}

fn semop_common(
    semid: i32,
    sops_ptr: usize,
    nsops: usize,
    timeout: Option<axhal::time::TimeValue>,
) -> AxResult<isize> {
    if nsops == 0 {
        return Err(AxError::InvalidInput);
    }
    if nsops > SEMOPM {
        return Err(AxError::from(LinuxError::E2BIG));
    }
    let sops: Vec<Sembuf> = vm_load(sops_ptr as *const Sembuf, nsops)?;

    let uid = sys_geteuid()? as u32;
    let gid = sys_getegid()? as u32;
    let pid = current_pid();
    let deadline = timeout.map(|timeout| wall_time().saturating_add(timeout));

    {
        let mut manager = SEM_MANAGER.lock();
        match attempt_semop(&mut manager, semid, &sops, pid, uid, gid, false)? {
            Attempt::Done { waiters } => {
                drop(manager);
                waiters.wake();
                return Ok(0);
            }
            Attempt::Wait { .. } => {}
        }
    }

    if deadline.is_some_and(|deadline| wall_time() >= deadline) {
        let mut manager = SEM_MANAGER.lock();
        return match attempt_semop(&mut manager, semid, &sops, pid, uid, gid, true)? {
            Attempt::Done { waiters } => {
                drop(manager);
                waiters.wake();
                Ok(0)
            }
            Attempt::Wait { .. } => Err(AxError::WouldBlock),
        };
    }

    let mut waiter_guard = WaitGuard::new();
    let result = block_on(interruptible(timeout_at(
        deadline,
        poll_fn(|cx| {
            let mut manager = SEM_MANAGER.lock();
            match attempt_semop(&mut manager, semid, &sops, pid, uid, gid, true) {
                Ok(Attempt::Done { waiters }) => {
                    drop(manager);
                    waiters.wake();
                    Poll::Ready(Ok(()))
                }
                Ok(Attempt::Wait {
                    waiters,
                    sem_num,
                    kind,
                }) => {
                    waiter_guard.register(&waiters, cx.waker(), sem_num, kind);
                    drop(manager);
                    Poll::Pending
                }
                Err(err) => Poll::Ready(Err(err)),
            }
        }),
    )));
    drop(waiter_guard);

    let interrupted = result.is_err();
    match result {
        Ok(Ok(Ok(()))) => Ok(0),
        Ok(Ok(Err(err))) => Err(err),
        Ok(Err(_)) | Err(_) => {
            let mut manager = SEM_MANAGER.lock();
            match attempt_semop(&mut manager, semid, &sops, pid, uid, gid, true)? {
                Attempt::Done { waiters } => {
                    drop(manager);
                    waiters.wake();
                    Ok(0)
                }
                Attempt::Wait { .. } => {
                    if interrupted {
                        Err(AxError::Interrupted)
                    } else {
                        Err(AxError::WouldBlock)
                    }
                }
            }
        }
    }
}

pub fn sys_semop(semid: i32, sops: usize, nsops: usize) -> AxResult<isize> {
    semop_common(semid, sops, nsops, None)
}

pub fn sys_semtimedop(semid: i32, sops: usize, nsops: usize, timeout: usize) -> AxResult<isize> {
    let timeout = if timeout == 0 {
        None
    } else {
        let ts = *UserConstPtr::<timespec>::from(timeout).get_as_ref()?;
        Some(ts.try_into_time_value()?)
    };
    semop_common(semid, sops, nsops, timeout)
}

pub fn sys_semget(key: i32, nsems: i32, semflg: i32) -> AxResult<isize> {
    if !(0..=SEMMSL).contains(&nsems) {
        return Err(AxError::InvalidInput);
    }
    let uid = sys_geteuid()? as u32;
    let gid = sys_getegid()? as u32;
    let mut manager = SEM_MANAGER.lock();
    let sets = &mut manager.sets;
    if key != IPC_PRIVATE {
        if let Some((&semid, set)) = sets.iter().find(|(_, set)| set.key == key) {
            if semflg & IPC_CREAT != 0 && semflg & IPC_EXCL != 0 {
                return Err(AxError::AlreadyExists);
            }
            if nsems as u64 > set.ds.sem_nsems {
                return Err(AxError::InvalidInput);
            }
            if !has_ipc_access(&set.ds.sem_perm, uid, gid, semflg as u32) {
                return Err(AxError::from(LinuxError::EACCES));
            }
            return Ok(semid as isize);
        }
        if semflg & IPC_CREAT == 0 {
            return Err(AxError::from(LinuxError::ENOENT));
        }
    }
    if nsems <= 0 {
        return Err(AxError::InvalidInput);
    }

    let semid = NEXT_SEMID.fetch_add(1, Ordering::Relaxed);
    sets.insert(
        semid,
        SemaphoreSet::new(
            key,
            nsems as usize,
            (semflg as u32) & IPC_MODE_MASK,
            uid,
            gid,
        ),
    );
    Ok(semid as isize)
}

fn reset_undo(
    undo: &mut BTreeMap<Pid, BTreeMap<i32, BTreeMap<u16, i32>>>,
    semid: i32,
    semnum: Option<usize>,
) {
    undo.retain(|_, per_proc| {
        if let Some(adjustments) = per_proc.get_mut(&semid) {
            if let Some(semnum) = semnum {
                adjustments.remove(&(semnum as u16));
            } else {
                adjustments.clear();
            }
            if adjustments.is_empty() {
                per_proc.remove(&semid);
            }
        }
        !per_proc.is_empty()
    });
}

pub fn sys_semctl(semid: i32, semnum: i32, cmd: i32, arg: usize) -> AxResult<isize> {
    if semid < 0 {
        return Err(AxError::InvalidInput);
    }
    let uid = sys_geteuid()? as u32;
    let gid = sys_getegid()? as u32;
    let pid = current_pid();
    match cmd {
        IPC_SET => {
            let input = *UserConstPtr::<SemidDs>::from(arg).get_as_ref()?;
            let mut manager = SEM_MANAGER.lock();
            let set = manager.sets.get_mut(&semid).ok_or(AxError::InvalidInput)?;
            if !is_ipc_owner(&set.ds.sem_perm, uid) {
                return Err(AxError::from(LinuxError::EPERM));
            }
            set.ds.sem_perm.uid = input.sem_perm.uid;
            set.ds.sem_perm.gid = input.sem_perm.gid;
            set.ds.sem_perm.mode =
                (set.ds.sem_perm.mode & !IPC_MODE_MASK) | (input.sem_perm.mode & IPC_MODE_MASK);
            set.ds.sem_ctime = monotonic_time_nanos() as __kernel_time_t;
            Ok(0)
        }
        IPC_RMID => {
            let removed = {
                let mut manager = SEM_MANAGER.lock();
                let owner = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
                if !is_ipc_owner(&owner.ds.sem_perm, uid) {
                    return Err(AxError::from(LinuxError::EPERM));
                }
                let removed = manager
                    .sets
                    .remove(&semid)
                    .expect("semaphore set disappeared");
                reset_undo(&mut manager.undo, semid, None);
                removed
            };
            removed.waiters.wake();
            Ok(0)
        }
        IPC_STAT | SEM_STAT | SEM_STAT_ANY => {
            let ds = {
                let manager = SEM_MANAGER.lock();
                let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
                if cmd != SEM_STAT_ANY && !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_READ) {
                    return Err(AxError::from(LinuxError::EACCES));
                }
                set.ds
            };
            *UserPtr::<SemidDs>::from(arg).get_as_mut()? = ds;
            if cmd == IPC_STAT {
                Ok(0)
            } else {
                Ok(semid as isize)
            }
        }
        IPC_INFO | SEM_INFO => {
            let (highest, count, total) = {
                let manager = SEM_MANAGER.lock();
                let highest = manager.sets.keys().next_back().copied().unwrap_or(0);
                let count = manager.sets.len() as i32;
                let total = manager
                    .sets
                    .values()
                    .map(|set| set.values.len() as i32)
                    .sum();
                (highest, count, total)
            };
            let info = if cmd == SEM_INFO {
                Seminfo {
                    semmap: SEMMAP,
                    semmni: SEMMNI,
                    semmns: SEMMNS,
                    semmnu: SEMMNU,
                    semmsl: SEMMSL,
                    semopm: SEMOPM as i32,
                    semume: SEMUME,
                    semusz: count,
                    semvmx: SEMVMX,
                    semaem: total,
                }
            } else {
                Seminfo {
                    semmap: SEMMAP,
                    semmni: SEMMNI,
                    semmns: SEMMNS,
                    semmnu: SEMMNU,
                    semmsl: SEMMSL,
                    semopm: SEMOPM as i32,
                    semume: SEMUME,
                    semusz: SEMUSZ,
                    semvmx: SEMVMX,
                    semaem: SEMAEM,
                }
            };
            *UserPtr::<Seminfo>::from(arg).get_as_mut()? = info;
            Ok(highest as isize)
        }
        GETVAL => {
            let manager = SEM_MANAGER.lock();
            let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
            if !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_READ) {
                return Err(AxError::from(LinuxError::EACCES));
            }
            let index = semnum as usize;
            let value = *set.values.get(index).ok_or(AxError::InvalidInput)?;
            Ok(value as isize)
        }
        GETPID => {
            let manager = SEM_MANAGER.lock();
            let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
            if !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_READ) {
                return Err(AxError::from(LinuxError::EACCES));
            }
            let value = *set
                .sem_pids
                .get(semnum as usize)
                .ok_or(AxError::InvalidInput)?;
            Ok(value as isize)
        }
        GETNCNT | GETZCNT => {
            let manager = SEM_MANAGER.lock();
            let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
            if !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_READ) {
                return Err(AxError::from(LinuxError::EACCES));
            }
            let index = semnum as usize;
            if index >= set.values.len() {
                return Err(AxError::InvalidInput);
            }
            let kind = if cmd == GETNCNT {
                WaitKind::Increase
            } else {
                WaitKind::Zero
            };
            Ok(set.waiters.count(index, kind) as isize)
        }
        GETALL => {
            let values = {
                let manager = SEM_MANAGER.lock();
                let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
                if !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_READ) {
                    return Err(AxError::from(LinuxError::EACCES));
                }
                set.values.clone()
            };
            vm_write_slice(arg as *mut u16, &values)?;
            Ok(0)
        }
        SETVAL => {
            let value = arg as i32;
            if !(0..=SEMVMX).contains(&value) {
                return Err(AxError::from(LinuxError::ERANGE));
            }
            let waiters = {
                let mut manager = SEM_MANAGER.lock();
                let SemManager { sets, undo } = &mut *manager;
                let set = sets.get_mut(&semid).ok_or(AxError::InvalidInput)?;
                let index = usize::try_from(semnum)
                    .ok()
                    .filter(|&index| index < set.values.len())
                    .ok_or(AxError::InvalidInput)?;
                if !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_WRITE) {
                    return Err(AxError::from(LinuxError::EACCES));
                }
                set.values[index] = value as u16;
                set.sem_pids[index] = pid;
                set.ds.sem_ctime = monotonic_time_nanos() as __kernel_time_t;
                let waiters = set.waiters.clone();
                reset_undo(undo, semid, Some(index));
                waiters
            };
            waiters.wake();
            Ok(0)
        }
        SETALL => {
            let waiters = {
                let mut manager = SEM_MANAGER.lock();
                let SemManager { sets, undo } = &mut *manager;
                let set = sets.get_mut(&semid).ok_or(AxError::InvalidInput)?;
                if !has_ipc_access(&set.ds.sem_perm, uid, gid, IPC_WRITE) {
                    return Err(AxError::from(LinuxError::EACCES));
                }
                let values: Vec<u16> = vm_load(arg as *const u16, set.values.len())?;
                if values.iter().any(|&value| value as i32 > SEMVMX) {
                    return Err(AxError::from(LinuxError::ERANGE));
                }
                set.values = values;
                set.sem_pids.fill(pid);
                set.ds.sem_ctime = monotonic_time_nanos() as __kernel_time_t;
                let waiters = set.waiters.clone();
                reset_undo(undo, semid, None);
                waiters
            };
            waiters.wake();
            Ok(0)
        }
        _ => Err(AxError::InvalidInput),
    }
}

pub fn format_sysvipc_sem() -> String {
    let manager = SEM_MANAGER.lock();
    let mut out = String::from(
        "       key      semid perms      nsems   uid   gid  cuid  cgid      otime      ctime\n",
    );
    for (&semid, set) in &manager.sets {
        let perm = &set.ds.sem_perm;
        let _ = writeln!(
            out,
            "{:10} {:10}  {:4o} {:10} {:5} {:5} {:5} {:5} {:10} {:10}",
            perm.key,
            semid,
            perm.mode,
            set.values.len(),
            perm.uid,
            perm.gid,
            perm.cuid,
            perm.cgid,
            (set.ds.sem_otime / 1_000_000_000) as u64,
            (set.ds.sem_ctime / 1_000_000_000) as u64,
        );
    }
    out
}

pub fn clear_proc_sem(pid: Pid) {
    let mut wake = Vec::new();
    {
        let mut manager = SEM_MANAGER.lock();
        let SemManager { sets, undo } = &mut *manager;
        if let Some(entries) = undo.remove(&pid) {
            for (semid, adjustments) in entries {
                let Some(set) = sets.get_mut(&semid) else {
                    continue;
                };
                let mut changed = false;
                for (semnum, adjustment) in adjustments {
                    let Some(value) = set.values.get_mut(semnum as usize) else {
                        continue;
                    };
                    let next = (*value as i32 + adjustment).clamp(0, SEMVMX) as u16;
                    if next != *value {
                        *value = next;
                        set.sem_pids[semnum as usize] = pid;
                        changed = true;
                    }
                }
                if changed {
                    set.ds.sem_otime = monotonic_time_nanos() as __kernel_time_t;
                    wake.push(set.waiters.clone());
                }
            }
        }
    }
    for waiters in wake {
        waiters.wake();
    }
}
