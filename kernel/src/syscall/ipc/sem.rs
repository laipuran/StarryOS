use alloc::collections::BTreeMap;
use core::sync::atomic::{AtomicI32, Ordering};

use axerrno::{AxError, AxResult};
use axhal::time::monotonic_time_nanos;
use axsync::Mutex;
use linux_raw_sys::{ctypes::c_ulong, general::*};

use super::{IPC_CREAT, IPC_EXCL, IPC_PRIVATE, IPC_RMID, IPC_STAT, IpcPerm};
use crate::{
    mm::UserPtr,
    syscall::{sys_getegid, sys_geteuid},
};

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
}

static NEXT_SEMID: AtomicI32 = AtomicI32::new(0);
static SEMAPHORE_SETS: Mutex<BTreeMap<i32, SemaphoreSet>> = Mutex::new(BTreeMap::new());

pub fn sys_semget(key: i32, nsems: i32, semflg: i32) -> AxResult<isize> {
    let uid = sys_geteuid()? as u32;
    let gid = sys_getegid()? as u32;
    let mut sets = SEMAPHORE_SETS.lock();
    if key != IPC_PRIVATE {
        if let Some((&semid, set)) = sets.iter().find(|(_, set)| set.key == key) {
            if semflg & IPC_CREAT != 0 && semflg & IPC_EXCL != 0 {
                return Err(AxError::AlreadyExists);
            }
            if nsems < 0 || nsems as u64 > set.ds.sem_nsems {
                return Err(AxError::InvalidInput);
            }
            return Ok(semid as isize);
        }
    }
    if nsems <= 0 || (key != IPC_PRIVATE && semflg & IPC_CREAT == 0) {
        return Err(AxError::InvalidInput);
    }

    let semid = NEXT_SEMID.fetch_add(1, Ordering::Relaxed);
    sets.insert(
        semid,
        SemaphoreSet {
            key,
            ds: SemidDs::new(key, nsems as usize, (semflg as u32) & 0o777, uid, gid),
        },
    );
    Ok(semid as isize)
}

pub fn sys_semctl(semid: i32, _semnum: i32, cmd: i32, arg: usize) -> AxResult<isize> {
    match cmd {
        IPC_STAT => {
            let sets = SEMAPHORE_SETS.lock();
            let set = sets.get(&semid).ok_or(AxError::InvalidInput)?;
            *UserPtr::<SemidDs>::from(arg).get_as_mut()? = set.ds;
            Ok(0)
        }
        IPC_RMID => SEMAPHORE_SETS
            .lock()
            .remove(&semid)
            .map(|_| 0)
            .ok_or(AxError::InvalidInput),
        _ => Err(AxError::Unsupported),
    }
}
