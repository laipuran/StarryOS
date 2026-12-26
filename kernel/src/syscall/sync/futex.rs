// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use axerrno::{AxError, AxResult};
use axhal::time::{monotonic_time, wall_time};
use axtask::current;
use linux_raw_sys::general::{
    FUTEX_CLOCK_REALTIME, FUTEX_CMD_MASK, FUTEX_CMP_REQUEUE, FUTEX_PRIVATE_FLAG, FUTEX_REQUEUE,
    FUTEX_WAIT, FUTEX_WAIT_BITSET, FUTEX_WAKE, FUTEX_WAKE_BITSET, robust_list_head, timespec,
};
use starry_vm::{VmMutPtr, VmPtr};

use crate::{
    task::{AsThread, FutexKey, futex_table_for, get_task},
    time::TimeValueLike,
};

fn assert_unsigned(value: u32) -> AxResult<u32> {
    if (value as i32) < 0 {
        Err(AxError::InvalidInput)
    } else {
        Ok(value)
    }
}

pub fn sys_futex(
    uaddr: *const u32,
    futex_op: u32,
    value: u32,
    timeout: *const timespec,
    uaddr2: *mut u32,
    value3: u32,
) -> AxResult<isize> {
    debug!(
        "sys_futex <= uaddr: {uaddr:?}, futex_op: {futex_op}, value: {value}, uaddr2: {uaddr2:?}, \
         value3: {value3}",
    );

    let command = futex_op & FUTEX_CMD_MASK as u32;
    let realtime = futex_op & FUTEX_CLOCK_REALTIME != 0;
    if realtime && command != FUTEX_WAIT_BITSET {
        return Err(AxError::Unsupported);
    }
    let bitset = if matches!(command, FUTEX_WAIT_BITSET | FUTEX_WAKE_BITSET) {
        if value3 == 0 {
            return Err(AxError::InvalidInput);
        }
        value3
    } else {
        u32::MAX
    };

    let key_for = |address: usize| {
        if !address.is_multiple_of(align_of::<u32>()) {
            return Err(AxError::InvalidInput);
        }
        Ok(if futex_op & FUTEX_PRIVATE_FLAG != 0 {
            FutexKey::Private { address }
        } else {
            FutexKey::new_current(address)
        })
    };
    let key = key_for(uaddr.addr())?;
    let futex_table = futex_table_for(&key);
    match command {
        FUTEX_WAIT | FUTEX_WAIT_BITSET => {
            let deadline = if let Some(ts) = timeout.nullable() {
                // FIXME: AnyBitPattern
                let ts = unsafe { ts.vm_read_uninit()?.assume_init() }.try_into_time_value()?;
                Some(if command == FUTEX_WAIT {
                    wall_time().saturating_add(ts)
                } else if realtime {
                    wall_time().saturating_add(ts.saturating_sub(crate::time::realtime()))
                } else {
                    wall_time().saturating_add(ts.saturating_sub(monotonic_time()))
                })
            } else {
                None
            };
            if uaddr.vm_read()? != value {
                return Err(AxError::WouldBlock);
            }

            if !futex_table
                .get_or_insert(&key)
                .wait_if(bitset, deadline, || Ok(uaddr.vm_read()? == value))?
            {
                return Err(AxError::WouldBlock);
            }
            Ok(0)
        }
        FUTEX_WAKE | FUTEX_WAKE_BITSET => {
            let count = futex_table
                .get(&key)
                .map_or(0, |futex| futex.wake(value as usize, bitset));
            axtask::yield_now();
            Ok(count as _)
        }
        FUTEX_REQUEUE | FUTEX_CMP_REQUEUE => {
            assert_unsigned(value)?;
            if command == FUTEX_CMP_REQUEUE && uaddr.vm_read()? != value3 {
                return Err(AxError::WouldBlock);
            }
            let value2 = assert_unsigned(timeout.addr() as u32)?;
            let key2 = key_for(uaddr2.addr())?;

            let mut count = 0;
            if let Some(futex) = futex_table.get(&key) {
                count = futex.wake(value as usize, u32::MAX);
                if count == value as usize && value2 != 0 {
                    let table2 = futex_table_for(&key2);
                    let futex2 = table2.get_or_insert(&key2);
                    count += futex.requeue(value2 as usize, &futex2);
                }
            }
            Ok(count as _)
        }
        _ => Err(AxError::Unsupported),
    }
}

pub fn sys_get_robust_list(
    tid: u32,
    head: *mut *const robust_list_head,
    size: *mut usize,
) -> AxResult<isize> {
    let task = get_task(tid)?;
    head.vm_write(task.as_thread().robust_list_head() as _)?;
    size.vm_write(size_of::<robust_list_head>())?;

    Ok(0)
}

pub fn sys_set_robust_list(head: *const robust_list_head, size: usize) -> AxResult<isize> {
    if size != size_of::<robust_list_head>() {
        return Err(AxError::InvalidInput);
    }
    current().as_thread().set_robust_list_head(head.addr());

    Ok(0)
}
