use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};
use core::{
    future::poll_fn,
    sync::atomic::{AtomicI32, Ordering},
    task::Poll,
};

use axerrno::{AxError, AxResult, LinuxError};
use axhal::time::{monotonic_time_nanos, wall_time};
use axpoll::PollSet;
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

use super::{
    IPC_CREAT, IPC_EXCL, IPC_INFO, IPC_PRIVATE, IPC_RMID, IPC_STAT, IpcPerm, has_ipc_permission,
};
use crate::{
    mm::{UserConstPtr, UserPtr},
    syscall::{sys_getegid, sys_geteuid},
    task::AsThread,
    time::TimeValueLike,
};

const SEM_IPC_NOWAIT: i32 = 0o4000;
const SEM_UNDO: i32 = 0x1000;
const GETVAL: i32 = 12;
const GETALL: i32 = 13;
const SETVAL: i32 = 16;
const SETALL: i32 = 17;
const SEMOPM: usize = 500;
const SEMMSL: i32 = 32000;
const SEMMNS: i32 = 1024000000;
const SEMMNI: i32 = 32000;
const SEMVMX: i32 = 32767;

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

struct SemaphoreSet {
    key: i32,
    ds: SemidDs,
    values: Vec<u16>,
    waiters: Arc<PollSet>,
}

impl SemaphoreSet {
    fn new(key: i32, nsems: usize, mode: u32, uid: u32, gid: u32) -> Self {
        Self {
            key,
            ds: SemidDs::new(key, nsems, mode, uid, gid),
            values: alloc::vec![0; nsems],
            waiters: Arc::new(PollSet::new()),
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
    Done { waiters: Arc<PollSet> },
    Wait { waiters: Arc<PollSet> },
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
        if !has_ipc_permission(&set.ds.sem_perm, uid, gid, modify) {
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
                    });
                }
                values[index] = next as u16;
            } else if current != 0 {
                if (op.sem_flg as i32) & SEM_IPC_NOWAIT != 0 {
                    return Err(AxError::from(LinuxError::EAGAIN));
                }
                return Ok(Attempt::Wait {
                    waiters: set.waiters.clone(),
                });
            }
        }
        (values, set.waiters.clone())
    };

    let set = sets.get_mut(&semid).expect("semaphore set disappeared");
    set.values = new_values;
    set.ds.sem_otime = monotonic_time_nanos() as __kernel_time_t;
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
                Ok(Attempt::Wait { waiters }) => {
                    waiters.register(cx.waker());
                    drop(manager);
                    Poll::Pending
                }
                Err(err) => Poll::Ready(Err(err)),
            }
        }),
    )));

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
    let uid = sys_geteuid()? as u32;
    let gid = sys_getegid()? as u32;
    let mut manager = SEM_MANAGER.lock();
    let sets = &mut manager.sets;
    if key != IPC_PRIVATE
        && let Some((&semid, set)) = sets.iter().find(|(_, set)| set.key == key)
    {
        if semflg & IPC_CREAT != 0 && semflg & IPC_EXCL != 0 {
            return Err(AxError::AlreadyExists);
        }
        if nsems < 0 || nsems as u64 > set.ds.sem_nsems {
            return Err(AxError::InvalidInput);
        }
        return Ok(semid as isize);
    }
    if nsems <= 0 || (key != IPC_PRIVATE && semflg & IPC_CREAT == 0) {
        return Err(AxError::InvalidInput);
    }

    let semid = NEXT_SEMID.fetch_add(1, Ordering::Relaxed);
    sets.insert(
        semid,
        SemaphoreSet::new(key, nsems as usize, (semflg as u32) & 0o777, uid, gid),
    );
    Ok(semid as isize)
}

pub fn sys_semctl(semid: i32, semnum: i32, cmd: i32, arg: usize) -> AxResult<isize> {
    let uid = sys_geteuid()? as u32;
    let gid = sys_getegid()? as u32;
    match cmd {
        IPC_STAT => {
            let manager = SEM_MANAGER.lock();
            let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
            *UserPtr::<SemidDs>::from(arg).get_as_mut()? = set.ds;
            Ok(0)
        }
        IPC_RMID => {
            let removed = {
                let mut manager = SEM_MANAGER.lock();
                let removed = manager.sets.remove(&semid);
                if removed.is_some() {
                    for undo in manager.undo.values_mut() {
                        undo.remove(&semid);
                    }
                }
                removed
            };
            let set = removed.ok_or(AxError::InvalidInput)?;
            set.waiters.wake();
            Ok(0)
        }
        IPC_INFO => {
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
            let info = Seminfo {
                semmap: 0,
                semmni: SEMMNI,
                semmns: SEMMNS,
                semmnu: 0,
                semmsl: SEMMSL,
                semopm: SEMOPM as i32,
                semume: 0,
                semusz: count,
                semvmx: SEMVMX,
                semaem: total,
            };
            *UserPtr::<Seminfo>::from(arg).get_as_mut()? = info;
            Ok(highest as isize)
        }
        GETVAL => {
            let manager = SEM_MANAGER.lock();
            let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
            if !has_ipc_permission(&set.ds.sem_perm, uid, gid, false) {
                return Err(AxError::from(LinuxError::EACCES));
            }
            let index = semnum as usize;
            let value = *set.values.get(index).ok_or(AxError::InvalidInput)?;
            Ok(value as isize)
        }
        GETALL => {
            let values = {
                let manager = SEM_MANAGER.lock();
                let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
                if !has_ipc_permission(&set.ds.sem_perm, uid, gid, false) {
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
                let set = manager.sets.get_mut(&semid).ok_or(AxError::InvalidInput)?;
                if !has_ipc_permission(&set.ds.sem_perm, uid, gid, true) {
                    return Err(AxError::from(LinuxError::EACCES));
                }
                let index = semnum as usize;
                let slot = set.values.get_mut(index).ok_or(AxError::InvalidInput)?;
                *slot = value as u16;
                set.ds.sem_ctime = monotonic_time_nanos() as __kernel_time_t;
                set.waiters.clone()
            };
            waiters.wake();
            Ok(0)
        }
        SETALL => {
            let manager = SEM_MANAGER.lock();
            let set = manager.sets.get(&semid).ok_or(AxError::InvalidInput)?;
            if !has_ipc_permission(&set.ds.sem_perm, uid, gid, true) {
                return Err(AxError::from(LinuxError::EACCES));
            }
            let values: Vec<u16> = vm_load(arg as *const u16, set.values.len())?;
            if values.iter().any(|&value| value as i32 > SEMVMX) {
                return Err(AxError::from(LinuxError::ERANGE));
            }
            let waiters = set.waiters.clone();
            drop(manager);
            let mut manager = SEM_MANAGER.lock();
            if let Some(set) = manager.sets.get_mut(&semid) {
                set.values = values;
                set.ds.sem_ctime = monotonic_time_nanos() as __kernel_time_t;
            }
            waiters.wake();
            Ok(0)
        }
        _ => Err(AxError::Unsupported),
    }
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
