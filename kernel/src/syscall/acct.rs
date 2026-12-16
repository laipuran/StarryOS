//! BSD process accounting, Linux acct_v3 (AHZ = 100).
use core::{ffi::c_char, time::Duration};

use axerrno::{AxError, AxResult};
use axfs::{FS_CONTEXT, File, OpenOptions};
use axfs_ng_vfs::NodeType;
use axhal::time::monotonic_time;
use axio::prelude::*;
use axsync::Mutex;
use axtask::current;
use bytemuck::{Pod, Zeroable};
use linux_raw_sys::general::CAP_SYS_PACCT;

use crate::{
    mm::vm_load_string,
    task::{AsThread, ProcessData},
    time::realtime,
};

// Independent of user descriptor tables. Serialize appends and replacement so
// that no old-file write can complete after acct(NULL) returns.
static ACCOUNT: Mutex<Option<File>> = Mutex::new(None);

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy)]
struct Record {
    flags: u8,
    version: u8,
    tty: u16,
    status: u32,
    uid: u32,
    gid: u32,
    pid: u32,
    ppid: u32,
    start: u32,
    elapsed: u32,
    user: u16,
    system: u16,
    memory: u16,
    io: u16,
    blocks: u16,
    minor_faults: u16,
    major_faults: u16,
    swaps: u16,
    command: [u8; 16],
}

const _: () = assert!(size_of::<Record>() == 64);

fn ticks(time: Duration) -> u64 {
    (time.as_millis() / 10) as u64
}

// comp_t: 13-bit mantissa with a three-bit base-eight exponent.
fn compact(mut value: u64) -> u16 {
    let mut exp = 0;
    let mut round = false;
    while value >= 8192 {
        round = value & 4 != 0;
        value >>= 3;
        exp += 1;
    }
    value += u64::from(round);
    if value == 8192 {
        value >>= 3;
        exp += 1;
    }
    if exp > 7 {
        u16::MAX
    } else {
        (exp << 13) | value as u16
    }
}

// Encode positive IEEE-754 binary32 without touching the user FPU state.
fn elapsed_bits(ticks: u64) -> u32 {
    if ticks == 0 {
        return 0;
    }
    let shift = ticks.leading_zeros();
    ((190 - shift) << 23) | (((ticks << shift) >> 40) as u32 & 0x7fffff)
}

fn append(mut file: &File, process: &ProcessData, status: u32) {
    let creds = process.credentials();
    let elapsed = monotonic_time() - process.started;
    let (user, system) = process.cpu.times();
    let mut record = Record {
        flags: u8::from(!process.did_exec()) | if status & 0x7f != 0 { 0x10 } else { 0 },
        version: 3,
        status,
        uid: creds.real_uid,
        gid: creds.real_gid,
        pid: process.proc.pid(),
        ppid: process.proc.parent().map_or(0, |parent| parent.pid()),
        start: realtime()
            .as_secs()
            .saturating_sub(elapsed.as_secs())
            .min(u32::MAX as u64) as u32,
        elapsed: elapsed_bits(ticks(elapsed)),
        user: compact(ticks(user)),
        system: compact(ticks(system)),
        ..Record::zeroed()
    };
    let name = current().name();
    let len = name.len().min(record.command.len() - 1);
    record.command[..len].copy_from_slice(&name.as_bytes()[..len]);
    if let Err(err) = file.write_all(bytemuck::bytes_of(&record)) {
        warn!("acct: failed to append record: {err:?}");
    }
}

pub(crate) fn account_exit(process: &ProcessData) {
    if let Some(file) = ACCOUNT.lock().as_ref() {
        append(file, process, process.proc.exit_code() as u32);
    }
}

pub(super) fn sys_acct(path: *const c_char) -> AxResult<isize> {
    let task = current();
    let process = &task.as_thread().proc_data;
    // Same effective-UID/capability policy as CAP_SYS_TIME.
    if process.credentials().effective_uid != 0
        || process.capabilities().effective[0] & (1 << CAP_SYS_PACCT) == 0
    {
        return Err(AxError::OperationNotPermitted);
    }
    let next = if path.is_null() {
        None
    } else {
        let path = vm_load_string(path)?;
        if path.len() >= 4096 {
            return Err(AxError::NameTooLong);
        }
        if path.is_empty() {
            return Err(AxError::NotFound);
        }
        let location = FS_CONTEXT.lock().resolve(path.as_str())?;
        if path.ends_with('/') && !location.is_dir() {
            return Err(AxError::NotADirectory);
        }
        match location.node_type() {
            NodeType::Directory => return Err(AxError::IsADirectory),
            NodeType::RegularFile => (),
            _ => return Err(AxError::PermissionDenied),
        }
        if location.is_read_only() {
            return Err(AxError::ReadOnlyFilesystem);
        }
        Some(
            OpenOptions::new()
                .append(true)
                .open_loc(location)?
                .into_file()?,
        )
    };
    let mut active = ACCOUNT.lock();
    // Linux closes the old accounting stream with the caller's record.
    if let Some(file) = active.as_ref() {
        append(file, process, 0);
    }
    *active = next;
    Ok(0)
}
