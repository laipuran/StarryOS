// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use axerrno::{AxError, AxResult, LinuxError};
use axhal::time::{TimeValue, monotonic_time, monotonic_time_nanos, nanos_to_ticks};
use axtask::current;
use kspin::SpinNoIrq;
use linux_raw_sys::general::{
    __kernel_clockid_t, CAP_SYS_TIME, CLOCK_BOOTTIME, CLOCK_BOOTTIME_ALARM, CLOCK_MONOTONIC,
    CLOCK_MONOTONIC_COARSE, CLOCK_MONOTONIC_RAW, CLOCK_PROCESS_CPUTIME_ID, CLOCK_REALTIME,
    CLOCK_REALTIME_ALARM, CLOCK_REALTIME_COARSE, CLOCK_TAI, CLOCK_THREAD_CPUTIME_ID, itimerval,
    timespec, timeval, timezone,
};
use starry_vm::{VmMutPtr, VmPtr};

use crate::{
    task::{AsThread, ITimerType},
    time::{TimeValueLike, realtime, set_realtime},
};

fn clock_source(clock_id: __kernel_clockid_t) -> AxResult<fn() -> TimeValue> {
    Ok(match clock_id as u32 {
        CLOCK_REALTIME | CLOCK_REALTIME_COARSE | CLOCK_REALTIME_ALARM => realtime,
        CLOCK_MONOTONIC
        | CLOCK_MONOTONIC_RAW
        | CLOCK_MONOTONIC_COARSE
        | CLOCK_BOOTTIME
        | CLOCK_BOOTTIME_ALARM => monotonic_time,
        CLOCK_TAI => tai_time,
        CLOCK_PROCESS_CPUTIME_ID => || current().as_thread().proc_data.cpu.total(),
        CLOCK_THREAD_CPUTIME_ID => || {
            let (utime, stime) = current().as_thread().cpu_times();
            utime + stime
        },
        _ => return Err(AxError::InvalidInput),
    })
}

pub fn sys_clock_gettime(clock_id: __kernel_clockid_t, ts: *mut timespec) -> AxResult<isize> {
    let now = clock_source(clock_id)?();
    ts.vm_write(timespec::from_time_value(now))?;
    Ok(0)
}

pub fn sys_clock_settime(clock_id: __kernel_clockid_t, ts: *const timespec) -> AxResult<isize> {
    if clock_id as u32 != CLOCK_REALTIME {
        return Err(AxError::InvalidInput);
    }
    // SAFETY: timespec contains only integer fields.
    let time = unsafe { ts.vm_read_uninit()?.assume_init() }.try_into_time_value()?;
    if !has_sys_time_cap() {
        return Err(AxError::from(LinuxError::EPERM));
    }
    set_realtime(time)?;
    Ok(0)
}

pub fn sys_gettimeofday(tv: *mut timeval, tz: *mut timezone) -> AxResult<isize> {
    if let Some(tv) = tv.nullable() {
        tv.vm_write(timeval::from_time_value(realtime()))?;
    }
    if let Some(tz) = tz.nullable() {
        // The kernel uses UTC and has no configurable legacy timezone.
        tz.vm_write(timezone {
            tz_minuteswest: 0,
            tz_dsttime: 0,
        })?;
    }
    Ok(0)
}

pub fn sys_clock_getres(clock_id: __kernel_clockid_t, res: *mut timespec) -> AxResult<isize> {
    clock_source(clock_id)?;
    if let Some(res) = res.nullable() {
        res.vm_write(timespec::from_time_value(TimeValue::from_micros(1)))?;
    }
    Ok(0)
}

#[repr(C)]
pub struct Tms {
    /// user time
    tms_utime: usize,
    /// system time
    tms_stime: usize,
    /// user time of children
    tms_cutime: usize,
    /// system time of children
    tms_cstime: usize,
}

pub fn sys_times(tms: *mut Tms) -> AxResult<isize> {
    let (utime, stime) = current().as_thread().cpu_times();
    let utime = utime.as_micros() as usize;
    let stime = stime.as_micros() as usize;
    tms.vm_write(Tms {
        tms_utime: utime,
        tms_stime: stime,
        tms_cutime: utime,
        tms_cstime: stime,
    })?;
    Ok(nanos_to_ticks(monotonic_time_nanos()) as _)
}

pub fn sys_getitimer(which: i32, value: *mut itimerval) -> AxResult<isize> {
    let ty = ITimerType::from_repr(which).ok_or(AxError::InvalidInput)?;
    let (it_interval, it_value) = current().as_thread().get_itimer(ty);

    value.vm_write(itimerval {
        it_interval: timeval::from_time_value(it_interval),
        it_value: timeval::from_time_value(it_value),
    })?;
    Ok(0)
}

pub fn sys_setitimer(
    which: i32,
    new_value: *const itimerval,
    old_value: *mut itimerval,
) -> AxResult<isize> {
    let ty = ITimerType::from_repr(which).ok_or(AxError::InvalidInput)?;
    let curr = current();

    let (interval, remained) = match new_value.nullable() {
        Some(new_value) => {
            // FIXME: AnyBitPattern
            let new_value = unsafe { new_value.vm_read_uninit()?.assume_init() };
            (
                new_value.it_interval.try_into_time_value()?.as_nanos() as usize,
                new_value.it_value.try_into_time_value()?.as_nanos() as usize,
            )
        }
        None => (0, 0),
    };

    debug!("sys_setitimer <= type: {ty:?}, interval: {interval:?}, remained: {remained:?}");

    let old = curr.as_thread().set_itimer(ty, interval, remained);

    if let Some(old_value) = old_value.nullable() {
        old_value.vm_write(itimerval {
            it_interval: timeval::from_time_value(old.0),
            it_value: timeval::from_time_value(old.1),
        })?;
    }
    Ok(0)
}

const ADJ_OFFSET: u32 = 0x0001;
const ADJ_FREQUENCY: u32 = 0x0002;
const ADJ_MAXERROR: u32 = 0x0004;
const ADJ_ESTERROR: u32 = 0x0008;
const ADJ_STATUS: u32 = 0x0010;
const ADJ_TIMECONST: u32 = 0x0020;
const ADJ_TAI: u32 = 0x0080;
const ADJ_SETOFFSET: u32 = 0x0100;
const ADJ_MICRO: u32 = 0x1000;
const ADJ_NANO: u32 = 0x2000;
const ADJ_TICK: u32 = 0x4000;
const ADJ_ADJTIME: u32 = 0x8000;
const ADJ_OFFSET_SINGLESHOT: u32 = 0x8001;
const ADJ_OFFSET_SS_READ: u32 = 0xa001;
const ADJ_ALL: u32 = ADJ_OFFSET
    | ADJ_FREQUENCY
    | ADJ_MAXERROR
    | ADJ_ESTERROR
    | ADJ_STATUS
    | ADJ_TIMECONST
    | ADJ_TAI
    | ADJ_SETOFFSET
    | ADJ_MICRO
    | ADJ_NANO
    | ADJ_TICK
    | ADJ_ADJTIME;

const STA_INS: i32 = 0x0010;
const STA_DEL: i32 = 0x0020;
const STA_UNSYNC: i32 = 0x0040;
const STA_NANO: i32 = 0x2000;
const STA_RONLY: i32 = 0xff00;

const TIME_OK: isize = 0;
const TIME_INS: isize = 1;
const TIME_DEL: isize = 2;
const TIME_ERROR: isize = 5;

const MAXFREQ_SCALED: i64 = 500 << 16;
const MAXPHASE: i64 = 500_000_000;
const TICK_USEC_MIN: i64 = 9_000;
const TICK_USEC_MAX: i64 = 11_000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimexTimeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Timex {
    pub modes: u32,
    pub _pad0: i32,
    pub offset: i64,
    pub freq: i64,
    pub maxerror: i64,
    pub esterror: i64,
    pub status: i32,
    pub _pad1: i32,
    pub constant: i64,
    pub precision: i64,
    pub tolerance: i64,
    pub time: TimexTimeval,
    pub tick: i64,
    pub ppsfreq: i64,
    pub jitter: i64,
    pub shift: i32,
    pub _pad2: i32,
    pub stabil: i64,
    pub jitcnt: i64,
    pub calcnt: i64,
    pub errcnt: i64,
    pub stbcnt: i64,
    pub tai: i32,
    pub _padding: [i32; 11],
}

struct TimexState {
    offset: i64,
    freq: i64,
    maxerror: i64,
    esterror: i64,
    status: i32,
    constant: i64,
    precision: i64,
    tolerance: i64,
    tick: i64,
    tai: i32,
}

static TIMEX_STATE: SpinNoIrq<TimexState> = SpinNoIrq::new(TimexState {
    offset: 0,
    freq: 0,
    maxerror: 500_000,
    esterror: 500_000,
    status: STA_UNSYNC,
    constant: 2,
    precision: 1,
    tolerance: MAXFREQ_SCALED,
    tick: 10_000,
    tai: 0,
});

pub(crate) fn tai_time() -> TimeValue {
    let offset = TIMEX_STATE.lock().tai;
    realtime() + TimeValue::from_secs(offset.max(0) as u64)
}

fn has_sys_time_cap() -> bool {
    let task = current();
    let proc_data = &task.as_thread().proc_data;
    let creds = proc_data.credentials();
    let caps = proc_data.capabilities();
    let cap_bit = 1u32 << CAP_SYS_TIME;
    creds.effective_uid == 0 && (caps.effective[0] & cap_bit) != 0
}

fn do_adjtimex(tx_ptr: *mut Timex) -> AxResult<isize> {
    let mut tx = unsafe { tx_ptr.vm_read_uninit()?.assume_init() };
    let modes = tx.modes;

    if modes & !ADJ_ALL != 0 {
        return Err(AxError::InvalidInput);
    }
    if modes & ADJ_ADJTIME != 0 && modes != ADJ_OFFSET_SINGLESHOT && modes != ADJ_OFFSET_SS_READ {
        return Err(AxError::InvalidInput);
    }
    if modes & (ADJ_MICRO | ADJ_NANO) == (ADJ_MICRO | ADJ_NANO) {
        return Err(AxError::InvalidInput);
    }
    if modes != 0 && modes != ADJ_OFFSET_SS_READ && !has_sys_time_cap() {
        return Err(AxError::from(LinuxError::EPERM));
    }

    let mut state = TIMEX_STATE.lock();

    if modes & ADJ_TICK != 0 && !(TICK_USEC_MIN..=TICK_USEC_MAX).contains(&tx.tick) {
        return Err(AxError::InvalidInput);
    }
    if modes & ADJ_MAXERROR != 0 && tx.maxerror < 0 {
        return Err(AxError::InvalidInput);
    }
    if modes & ADJ_ESTERROR != 0 && tx.esterror < 0 {
        return Err(AxError::InvalidInput);
    }
    if modes & ADJ_TAI != 0 && tx.constant < 0 {
        return Err(AxError::InvalidInput);
    }

    let mut nano = (state.status & STA_NANO) != 0;
    if modes & ADJ_NANO != 0 {
        nano = true;
    } else if modes & ADJ_MICRO != 0 {
        nano = false;
    }

    if modes & ADJ_SETOFFSET != 0 {
        let subsec_limit = if nano { 1_000_000_000 } else { 1_000_000 };
        if tx.time.tv_usec < 0 || tx.time.tv_usec >= subsec_limit {
            return Err(AxError::InvalidInput);
        }
    }

    if modes != 0 && modes != ADJ_OFFSET_SS_READ {
        if modes & ADJ_NANO != 0 {
            state.status |= STA_NANO;
        } else if modes & ADJ_MICRO != 0 {
            state.status &= !STA_NANO;
        }
        if modes & ADJ_STATUS != 0 {
            state.status = (state.status & STA_RONLY) | (tx.status & !STA_RONLY);
        }
        if modes & ADJ_FREQUENCY != 0 {
            state.freq = tx.freq.clamp(-MAXFREQ_SCALED, MAXFREQ_SCALED);
        }
        if modes & ADJ_MAXERROR != 0 {
            state.maxerror = tx.maxerror;
        }
        if modes & ADJ_ESTERROR != 0 {
            state.esterror = tx.esterror;
        }
        if modes & ADJ_TIMECONST != 0 {
            state.constant = tx.constant.clamp(0, 10);
        }
        if modes & ADJ_TAI != 0 {
            state.tai = tx.constant as i32;
            crate::task::wake_alarms();
        }
        if modes & ADJ_TICK != 0 {
            state.tick = tx.tick;
        }
        if modes & ADJ_OFFSET != 0 {
            let max_offset = if nano { MAXPHASE } else { MAXPHASE / 1000 };
            state.offset = tx.offset.clamp(-max_offset, max_offset);
        }
    }

    let now = realtime();
    let subsec = if (state.status & STA_NANO) != 0 {
        now.subsec_nanos() as i64
    } else {
        now.subsec_micros() as i64
    };

    tx.offset = state.offset;
    tx.freq = state.freq;
    tx.maxerror = state.maxerror;
    tx.esterror = state.esterror;
    tx.status = state.status;
    tx.constant = state.constant;
    tx.precision = state.precision;
    tx.tolerance = state.tolerance;
    tx.time = TimexTimeval {
        tv_sec: now.as_secs() as i64,
        tv_usec: subsec,
    };
    tx.tick = state.tick;
    tx.ppsfreq = 0;
    tx.jitter = 0;
    tx.shift = 0;
    tx.stabil = 0;
    tx.jitcnt = 0;
    tx.calcnt = 0;
    tx.errcnt = 0;
    tx.stbcnt = 0;
    tx.tai = state.tai;

    let result = if state.status & STA_UNSYNC != 0 {
        TIME_ERROR
    } else if state.status & STA_INS != 0 {
        TIME_INS
    } else if state.status & STA_DEL != 0 {
        TIME_DEL
    } else {
        TIME_OK
    };

    drop(state);
    tx_ptr.vm_write(tx)?;
    Ok(result)
}

pub fn sys_adjtimex(tx: *mut Timex) -> AxResult<isize> {
    do_adjtimex(tx)
}

pub fn sys_clock_adjtime(clock_id: __kernel_clockid_t, tx: *mut Timex) -> AxResult<isize> {
    match clock_id as u32 {
        CLOCK_REALTIME => do_adjtimex(tx),
        CLOCK_REALTIME_COARSE
        | CLOCK_REALTIME_ALARM
        | CLOCK_MONOTONIC
        | CLOCK_MONOTONIC_RAW
        | CLOCK_MONOTONIC_COARSE
        | CLOCK_BOOTTIME
        | CLOCK_BOOTTIME_ALARM
        | CLOCK_PROCESS_CPUTIME_ID
        | CLOCK_THREAD_CPUTIME_ID => Err(AxError::Unsupported),
        _ => Err(AxError::InvalidInput),
    }
}
