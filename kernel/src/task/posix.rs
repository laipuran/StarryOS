//! POSIX timers. CPU deadlines are sampled at accounting boundaries; wall
//! deadlines share the alarm worker but never change the scheduler clock.
use alloc::collections::{BTreeMap, BTreeSet};
use core::{
    sync::atomic::{AtomicU32, AtomicUsize, Ordering},
    time::Duration,
};

use axerrno::{AxError, AxResult};
use axhal::time::{monotonic_time, ticks_to_nanos, wall_time};
use axsync::Mutex;
use axtask::{WeakAxTaskRef, current};
use linux_raw_sys::general::*;
use starry_signal::{SignalInfo, Signo};
use starry_vm::{VmMutPtr, VmPtr};

use super::{AsThread, ProcessData, Thread, get_task, wake_alarms};
use crate::time::{TimeValueLike, realtime};

#[derive(Default)]
pub(crate) struct ProcessTime {
    user: AtomicUsize,
    system: AtomicUsize,
    next_id: AtomicU32,
    cpu_timers: AtomicUsize,
    timers: AtomicUsize,
}

impl ProcessTime {
    pub(super) fn add(&self, user: usize, system: usize) {
        self.add_user(user);
        self.add_system(system);
    }

    #[inline(always)]
    pub(super) fn add_user(&self, user: usize) {
        self.user.fetch_add(user, Ordering::Relaxed);
    }

    #[inline(always)]
    pub(super) fn add_system(&self, system: usize) {
        self.system.fetch_add(system, Ordering::Relaxed);
    }

    pub(crate) fn times(&self) -> (Duration, Duration) {
        (
            Duration::from_nanos(ticks_to_nanos(self.user.load(Ordering::Relaxed) as u64)),
            Duration::from_nanos(ticks_to_nanos(self.system.load(Ordering::Relaxed) as u64)),
        )
    }

    pub(crate) fn total(&self) -> Duration {
        let (user, system) = self.times();
        user + system
    }

    pub(crate) fn has_active_cpu_timers(&self) -> bool {
        self.cpu_timers.load(Ordering::Relaxed) != 0
    }
}

enum Clock {
    Real,
    Tai,
    Mono,
    Process,
    Thread(WeakAxTaskRef),
}

#[derive(Clone, Copy)]
struct Notification {
    signo: Signo,
    value: usize,
    target: Option<u32>,
}

struct Timer {
    clock: Clock,
    notify: Option<Notification>,
    absolute: bool,
    deadline: Option<Duration>,
    interval: Duration,
    pending: bool,
    overrun: i32,
    generation: i32,
}

// Keep wall-clock scans independent of CPU timers.
struct TimerPool {
    entries: BTreeMap<Key, Timer>,
    wall: BTreeSet<Key>,
}

// PIDs are allocated monotonically. Serialize delivery against delete, exec
// and exit; no timer lock is held during user copies or across an await.
type Key = (u32, i32);
static TIMERS: Mutex<TimerPool> = Mutex::new(TimerPool {
    entries: BTreeMap::new(),
    wall: BTreeSet::new(),
});
static TIMER_COUNT: AtomicUsize = AtomicUsize::new(0);

const MAX_GLOBAL_TIMERS: usize = 4096;
const MAX_PROCESS_TIMERS: usize = 1024;

fn reserve_count(count: &AtomicUsize, limit: usize) -> bool {
    count
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
            (value < limit).then_some(value + 1)
        })
        .is_ok()
}

fn release_timer_reservation(process: &ProcessData) {
    process.cpu.timers.fetch_sub(1, Ordering::Relaxed);
    TIMER_COUNT.fetch_sub(1, Ordering::Relaxed);
}

fn duration_from_nanos(nanos: u128) -> Duration {
    Duration::new(
        (nanos / 1_000_000_000) as u64,
        (nanos % 1_000_000_000) as u32,
    )
}

fn enqueue_notification(process: &ProcessData, notify: &Notification, sig: SignalInfo) -> bool {
    if notify.target.is_none() && notify.signo == Signo::SIGCONT {
        process.continue_process();
    }
    match notify.target {
        Some(tid) => {
            let Ok(task) = get_task(tid) else {
                return false;
            };
            let Some(thread) = task.try_as_thread() else {
                return false;
            };
            let (queued, wake) = thread.signal.enqueue_signal(sig);
            if wake {
                task.interrupt();
            }
            queued
        }
        None => {
            let (queued, wake_tid) = process.signal.enqueue_signal(sig);
            if let Some(tid) = wake_tid
                && let Ok(task) = get_task(tid)
            {
                task.interrupt();
            }
            queued
        }
    }
}

impl Timer {
    fn cpu(&self) -> bool {
        matches!(self.clock, Clock::Process | Clock::Thread(_))
    }

    fn cancel(&mut self, process: &ProcessData, id: i32) {
        if !core::mem::take(&mut self.pending) {
            return;
        }
        let notify = self.notify.unwrap();
        if let Some(tid) = notify.target {
            if let Ok(task) = get_task(tid) {
                task.as_thread().signal.cancel_timer(notify.signo, id);
            }
        } else {
            process.signal.cancel_timer(notify.signo, id);
        }
    }

    fn now(&self, process: Option<&ProcessData>) -> Duration {
        match &self.clock {
            Clock::Real if self.absolute => realtime(),
            Clock::Tai if self.absolute => crate::syscall::tai_time(),
            Clock::Process => process.unwrap().cpu.total(),
            Clock::Thread(task) => task.upgrade().map_or(Duration::ZERO, |task| {
                let (u, s) = task.as_thread().cpu_times();
                u + s
            }),
            _ => monotonic_time(),
        }
    }

    fn spec(&self, process: &ProcessData) -> itimerspec {
        let remaining = self.deadline.map_or(Duration::ZERO, |at| {
            let now = self.now(Some(process));
            if at > now {
                return at - now;
            }
            if self.interval.is_zero() {
                return Duration::ZERO;
            }
            self.interval - duration_from_nanos((now - at).as_nanos() % self.interval.as_nanos())
        });
        itimerspec {
            it_value: timespec::from_time_value(remaining),
            it_interval: timespec::from_time_value(self.interval),
        }
    }

    // Advance in one step even for a nanosecond period far in the past.
    fn advance(&mut self, now: Duration, at: Duration) -> i32 {
        if self.interval.is_zero() {
            self.deadline = None;
            return 0;
        }
        let late = (now - at).as_nanos();
        let period = self.interval.as_nanos();
        let remainder = duration_from_nanos(late % period);
        self.deadline = Some(now + (self.interval - remainder));
        (late / period).min(i32::MAX as u128) as i32
    }

    fn poll(&mut self, (pid, id): Key, process: Option<&ProcessData>) -> Option<Duration> {
        let at = self.deadline?;
        let notify = self.notify?;
        // Dequeue advances the entire blocked interval in one step. In
        // particular, timer_getoverrun still describes the last delivery.
        if self.pending {
            return None;
        }
        let now = self.now(process);
        if at > now {
            return Some(at - now);
        }
        let owner = super::get_process_data(pid).ok()?;
        let overrun = self.advance(now, at);
        let mut sig = SignalInfo::new_kernel(notify.signo);
        sig.set_code(SI_TIMER);
        // SAFETY: new_kernel zero-initializes the entire siginfo union.
        let fields = unsafe { &mut sig.0.__bindgen_anon_1.__bindgen_anon_1._sifields._timer };
        fields._tid = id;
        fields._overrun = overrun;
        fields._sigval.sival_ptr = notify.value as _;
        fields._sys_private = self.generation;
        self.pending = enqueue_notification(&owner, &notify, sig);
        if self.pending {
            return None;
        }
        // Ignored or coalesced: no dequeue will restart this timer.
        self.deadline
            .map(|next| (next - now).max(Duration::from_millis(1)))
    }
}

#[inline(always)]
pub(super) fn has_cpu_timers(thread: &Thread) -> bool {
    thread.proc_data.cpu.cpu_timers.load(Ordering::Relaxed) != 0
}

pub(super) fn poll_cpu(thread: &Thread) {
    let process = &thread.proc_data;
    if process.cpu.cpu_timers.load(Ordering::Relaxed) == 0 {
        return;
    }
    poll_active_cpu_timers(process);
}

#[cold]
fn poll_active_cpu_timers(process: &ProcessData) {
    let pid = process.proc.pid();
    let mut timers = TIMERS.lock();
    for (&key, timer) in timers.entries.range_mut((pid, i32::MIN)..=(pid, i32::MAX)) {
        if timer.cpu() {
            timer.poll(key, Some(process));
        }
    }
}

pub(super) fn poll_wall() -> Option<Duration> {
    let base = wall_time();
    let mut timers = TIMERS.lock();
    let TimerPool { entries, wall } = &mut *timers;
    let mut next = None;
    wall.retain(|&key| {
        let timer = entries.get_mut(&key).unwrap();
        if let Some(delay) = timer.poll(key, None) {
            next = Some(next.map_or(delay, |current: Duration| current.min(delay)));
        }
        timer.deadline.is_some()
    });
    drop(timers);
    next.map(|delay| base + delay.min(Duration::from_nanos(i64::MAX as u64)))
}

pub(crate) fn delivered(thread: &Thread, sig: &mut SignalInfo) -> bool {
    if sig.code() != SI_TIMER {
        return true;
    }
    // SAFETY: SI_TIMER selects the timer member. User-supplied notifications
    // have generation zero; never expose the internal cookie to userspace.
    let info = unsafe { &mut sig.0.__bindgen_anon_1.__bindgen_anon_1._sifields._timer };
    let generation = core::mem::take(&mut info._sys_private);
    if generation == 0 {
        return true;
    }
    let process = &thread.proc_data;
    let mut timers = TIMERS.lock();
    let Some(timer) = timers.entries.get_mut(&(process.proc.pid(), info._tid)) else {
        return false;
    };
    if timer.generation != generation || !timer.pending {
        return false;
    }
    timer.pending = false;
    timer.overrun = info._overrun;
    let now = timer.now(Some(process));
    if let Some(at) = timer.deadline
        && now >= at
    {
        let missed = timer.advance(now, at).saturating_add(1);
        timer.overrun = timer.overrun.saturating_add(missed);
    }
    // Keep timer_getoverrun and the siginfo delivered to userspace identical.
    info._overrun = timer.overrun;
    if !timer.cpu() && timer.deadline.is_some() {
        wake_alarms();
    }
    true
}

pub(crate) fn clear(process: &ProcessData) {
    // Exec is single-threaded; exit calls this after the last thread left.
    let removed = process.cpu.timers.swap(0, Ordering::Relaxed);
    if removed == 0 {
        return;
    }
    let pid = process.proc.pid();
    let mut timers = TIMERS.lock();
    timers.entries.retain(|&(owner, id), timer| {
        if owner == pid {
            timer.cancel(process, id);
        }
        owner != pid
    });
    timers.wall.retain(|(owner, _)| *owner != pid);
    drop(timers);
    process.cpu.cpu_timers.store(0, Ordering::Relaxed);
    TIMER_COUNT.fetch_sub(removed, Ordering::Relaxed);
    wake_alarms();
}

pub(crate) fn create(clock: u32, event: *const sigevent, out: *mut i32) -> AxResult<isize> {
    let task = current();
    let process = &task.as_thread().proc_data;
    let pid = process.proc.pid();
    let clock = match clock {
        CLOCK_MONOTONIC | CLOCK_BOOTTIME | CLOCK_BOOTTIME_ALARM => Clock::Mono,
        CLOCK_REALTIME | CLOCK_REALTIME_ALARM => Clock::Real,
        CLOCK_TAI => Clock::Tai,
        CLOCK_PROCESS_CPUTIME_ID => Clock::Process,
        CLOCK_THREAD_CPUTIME_ID => Clock::Thread(alloc::sync::Arc::downgrade(&task)),
        _ => return Err(AxError::InvalidInput),
    };
    let default_notify = event.is_null();
    let mut notify = if default_notify {
        Some(Notification {
            signo: Signo::SIGALRM,
            value: 0,
            target: None,
        })
    } else {
        // SAFETY: sigevent consists of integers and raw pointer bits.
        let event = unsafe { event.vm_read_uninit()?.assume_init() };
        match event.sigev_notify as u32 {
            SIGEV_NONE => None,
            SIGEV_SIGNAL | SIGEV_THREAD_ID => {
                let signo = u8::try_from(event.sigev_signo)
                    .ok()
                    .and_then(Signo::from_repr)
                    .ok_or(AxError::InvalidInput)?;
                let target = if event.sigev_notify as u32 == SIGEV_THREAD_ID {
                    let tid = unsafe { event._sigev_un._tid } as u32;
                    if !get_task(tid).is_ok_and(|t| {
                        t.try_as_thread()
                            .is_some_and(|th| th.proc_data.proc.pid() == pid)
                    }) {
                        return Err(AxError::InvalidInput);
                    }
                    Some(tid)
                } else {
                    None
                };
                Some(Notification {
                    signo,
                    value: unsafe { event.sigev_value.sival_ptr } as usize,
                    target,
                })
            }
            _ => return Err(AxError::InvalidInput),
        }
    };
    if !reserve_count(&TIMER_COUNT, MAX_GLOBAL_TIMERS) {
        return Err(AxError::WouldBlock);
    }
    if !reserve_count(&process.cpu.timers, MAX_PROCESS_TIMERS) {
        TIMER_COUNT.fetch_sub(1, Ordering::Relaxed);
        return Err(AxError::WouldBlock);
    }
    let id = match process
        .cpu
        .next_id
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
            (n <= i32::MAX as u32).then_some(n + 1)
        }) {
        Ok(id) => id as i32,
        Err(_) => {
            release_timer_reservation(process);
            return Err(AxError::WouldBlock);
        }
    };
    if default_notify {
        notify.as_mut().unwrap().value = id as usize;
    }
    if let Err(error) = out.vm_write(id) {
        release_timer_reservation(process);
        return Err(error.into());
    }

    let timer = Timer {
        clock,
        notify,
        absolute: false,
        deadline: None,
        interval: Duration::ZERO,
        pending: false,
        overrun: 0,
        generation: 0,
    };
    let key = (pid, id);
    let mut timers = TIMERS.lock();
    if timer.cpu() {
        process.cpu.cpu_timers.fetch_add(1, Ordering::Relaxed);
    }
    timers.entries.insert(key, timer);
    Ok(0)
}

pub(crate) fn set(
    id: i32,
    flags: u32,
    new: *const itimerspec,
    old: *mut itimerspec,
) -> AxResult<isize> {
    if new.is_null() || flags & !TIMER_ABSTIME != 0 {
        return Err(AxError::InvalidInput);
    }
    // SAFETY: itimerspec contains only integer fields.
    let spec = unsafe { new.vm_read_uninit()?.assume_init() };
    let value = spec.it_value.try_into_time_value()?;
    let interval = spec.it_interval.try_into_time_value()?;
    let task = current();
    let process = &task.as_thread().proc_data;
    let key = (process.proc.pid(), id);
    let mut timers = TIMERS.lock();
    let timer = timers.entries.get_mut(&key).ok_or(AxError::InvalidInput)?;
    let previous = old.nullable().map(|_| timer.spec(process));
    timer.cancel(process, id);
    timer.absolute = flags & TIMER_ABSTIME != 0;
    timer.deadline = if value.is_zero() {
        None
    } else if timer.absolute {
        Some(value)
    } else {
        Some(timer.now(Some(process)) + value)
    };
    timer.interval = interval;
    timer.generation = timer.generation.wrapping_add(1);
    if timer.generation == 0 {
        timer.generation = 1;
    }
    timer.overrun = 0;
    let wall = !timer.cpu();
    if wall {
        if timer.deadline.is_some() && timer.notify.is_some() {
            timers.wall.insert(key);
        } else {
            timers.wall.remove(&key);
        }
    }
    drop(timers);
    if wall {
        wake_alarms();
    }
    if let Some(previous) = previous {
        old.vm_write(previous)?;
    }
    Ok(0)
}

pub(crate) fn get(id: i32, out: *mut itimerspec) -> AxResult<isize> {
    let task = current();
    let process = &task.as_thread().proc_data;
    let spec = TIMERS
        .lock()
        .entries
        .get(&(process.proc.pid(), id))
        .ok_or(AxError::InvalidInput)?
        .spec(process);
    out.vm_write(spec)?;
    Ok(0)
}

pub(crate) fn overrun(id: i32) -> AxResult<isize> {
    let pid = current().as_thread().proc_data.proc.pid();
    Ok(TIMERS
        .lock()
        .entries
        .get(&(pid, id))
        .ok_or(AxError::InvalidInput)?
        .overrun as isize)
}

pub(crate) fn delete(id: i32) -> AxResult<isize> {
    let task = current();
    let process = &task.as_thread().proc_data;
    let key = (process.proc.pid(), id);
    let mut timers = TIMERS.lock();
    let mut timer = timers.entries.remove(&key).ok_or(AxError::InvalidInput)?;
    timer.cancel(process, id);
    timers.wall.remove(&key);
    let cpu = timer.cpu();
    drop(timers);

    release_timer_reservation(process);
    if cpu {
        process.cpu.cpu_timers.fetch_sub(1, Ordering::Relaxed);
    } else {
        wake_alarms();
    }
    Ok(0)
}
