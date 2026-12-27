// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
//! Time management module.

use alloc::{borrow::ToOwned, collections::binary_heap::BinaryHeap, sync::Arc};
use core::{
    mem,
    sync::atomic::{AtomicU8, AtomicUsize, Ordering},
    time::Duration,
};

use axhal::time::{NANOS_PER_SEC, TimeValue, current_ticks, ticks_to_nanos, wall_time};
use axtask::{
    WeakAxTaskRef, current,
    future::{block_on, timeout_at},
};
use event_listener::{Event, listener};
use kernel_guard::IrqSave;
use kspin::{BaseSpinLock, SpinNoIrq};
use lazy_static::lazy_static;
use starry_signal::{SignalSet, Signo};
use strum::FromRepr;

use crate::task::{Thread, poll_timer};

fn time_value_from_nanos(nanos: usize) -> TimeValue {
    let secs = nanos as u64 / NANOS_PER_SEC;
    let nsecs = nanos as u64 - secs * NANOS_PER_SEC;
    TimeValue::new(secs, nsecs as u32)
}

struct Entry {
    deadline: Duration,
    task: WeakAxTaskRef,
}
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.deadline == other.deadline
    }
}
impl Eq for Entry {}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Entry {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        other.deadline.cmp(&self.deadline)
    }
}

lazy_static! {
    // Renewal holds Thread::time with IRQs off, so it must not preempt a queue owner.
    static ref ALARM_LIST: SpinNoIrq<BinaryHeap<Entry>> = SpinNoIrq::new(BinaryHeap::new());
    static ref EVENT_NEW_TIMER: Event = Event::new();
}

/// The type of interval timer.
#[repr(i32)]
#[allow(non_camel_case_types)]
#[derive(Eq, PartialEq, Debug, Clone, Copy, FromRepr)]
pub enum ITimerType {
    /// 统计系统实际运行时间
    Real    = 0,
    /// 统计用户态运行时间
    Virtual = 1,
    /// 统计进程的所有用户态/内核态运行时间
    Prof    = 2,
}

/// Number of threads with an armed interval timer. Trap accounting reads this
/// lock-free gate to decide whether an idle thread can defer the kernel half
/// of its accounting to the next trap.
static ARMED_ITIMERS: AtomicUsize = AtomicUsize::new(0);

/// Returns whether any thread currently has an armed interval timer.
pub(super) fn itimers_armed() -> bool {
    ARMED_ITIMERS.load(Ordering::Relaxed) != 0
}

impl ITimerType {
    /// Returns the signal number associated with this timer type.
    pub fn signo(&self) -> Signo {
        match self {
            ITimerType::Real => Signo::SIGALRM,
            ITimerType::Virtual => Signo::SIGVTALRM,
            ITimerType::Prof => Signo::SIGPROF,
        }
    }
}

#[derive(Default)]
struct ITimer {
    interval_ns: usize,
    remained_ns: usize,
}

impl ITimer {
    pub fn new(interval_ns: usize, remained_ns: usize) -> Self {
        let result = Self {
            interval_ns,
            remained_ns,
        };
        result.renew_timer();
        result
    }

    pub fn update(&mut self, delta: usize) -> bool {
        if self.remained_ns == 0 {
            return false;
        }
        if self.remained_ns > delta {
            self.remained_ns -= delta;
            false
        } else {
            self.remained_ns = self.interval_ns;
            self.renew_timer();
            true
        }
    }

    pub fn renew_timer(&self) {
        if self.remained_ns > 0 {
            let deadline = wall_time() + Duration::from_nanos(self.remained_ns as u64);
            let mut guard = ALARM_LIST.lock();
            let should_wake = guard.peek().is_none_or(|it| it.deadline > deadline);
            guard.push(Entry {
                deadline,
                task: Arc::downgrade(&current()),
            });
            drop(guard);
            if should_wake {
                EVENT_NEW_TIMER.notify(1);
            }
        }
    }
}

/// Represents the state of the timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TimerState {
    /// Fallback state.
    None   = 0,
    /// The timer is running in user space.
    User   = 1,
    /// The timer is running in kernel space.
    Kernel = 2,
}

impl TimerState {
    #[inline(always)]
    const fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::User,
            2 => Self::Kernel,
            _ => Self::None,
        }
    }
}

const NO_PAUSE: usize = usize::MAX;
const STATE_MASK: u8 = 0x3;
const SLOW_FLAG: u8 = 0x4;
const STATE_NONE: u8 = TimerState::None as u8;
const STATE_USER: u8 = TimerState::User as u8;
const STATE_KERNEL: u8 = TimerState::Kernel as u8;

#[derive(Default)]
struct TimeTimers {
    itimers: [ITimer; 3],
    itimers_active: bool,
}

impl TimeTimers {
    fn set_itimer(
        &mut self,
        ty: ITimerType,
        interval_ns: usize,
        remained_ns: usize,
    ) -> (TimeValue, TimeValue) {
        let old = mem::replace(
            &mut self.itimers[ty as usize],
            ITimer::new(interval_ns, remained_ns),
        );
        self.refresh_active();
        (
            time_value_from_nanos(old.interval_ns),
            time_value_from_nanos(old.remained_ns),
        )
    }

    fn refresh_active(&mut self) {
        let active = self.itimers.iter().any(|timer| timer.remained_ns != 0);
        if active != self.itimers_active {
            self.itimers_active = active;
            if active {
                ARMED_ITIMERS.fetch_add(1, Ordering::Relaxed);
            } else {
                ARMED_ITIMERS.fetch_sub(1, Ordering::Relaxed);
            }
        }
    }

    fn get_itimer(&self, ty: ITimerType) -> (TimeValue, TimeValue) {
        let itimer = &self.itimers[ty as usize];
        (
            time_value_from_nanos(itimer.interval_ns),
            time_value_from_nanos(itimer.remained_ns),
        )
    }

    #[cold]
    fn update_itimer(&mut self, ty: ITimerType, delta: usize, mut emitter: impl FnMut(Signo)) {
        let index = ty as usize;
        if self.itimers[index].update(delta) {
            if self.itimers[index].remained_ns == 0 {
                self.refresh_active();
            }
            emitter(ty.signo());
        }
    }

    #[cold]
    fn poll_itimers(
        &mut self,
        state: TimerState,
        delta: usize,
        elapsed: usize,
        mut emitter: impl FnMut(Signo),
    ) {
        if matches!(state, TimerState::User) {
            self.update_itimer(ITimerType::Virtual, delta, &mut emitter);
        }
        if !matches!(state, TimerState::None) {
            self.update_itimer(ITimerType::Prof, delta, &mut emitter);
        }
        self.update_itimer(ITimerType::Real, elapsed, emitter);
    }
}

// TODO(mivik): preempting does not change the timer state currently
/// A manager for time-related operations.
///
/// The common no-timer accounting path uses relaxed atomics and no lock.
/// Once an interval timer is configured the thread switches permanently to
/// the locked path (`slow`), which also guards samples from the alarm task.
pub struct TimeManager {
    utime_ns: AtomicUsize,
    stime_ns: AtomicUsize,
    last_wall_ns: AtomicUsize,
    off_cpu_ns: AtomicUsize,
    paused_at: AtomicUsize,
    /// Low two bits hold `TimerState`; `SLOW_FLAG` marks interval timers in use.
    flags: AtomicU8,
    timers: BaseSpinLock<IrqSave, TimeTimers>,
}

impl Default for TimeManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TimeManager {
    fn drop(&mut self) {
        if self.timers.lock().itimers_active {
            ARMED_ITIMERS.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

impl TimeManager {
    pub(crate) fn new() -> Self {
        Self {
            utime_ns: AtomicUsize::new(0),
            stime_ns: AtomicUsize::new(0),
            last_wall_ns: AtomicUsize::new(0),
            off_cpu_ns: AtomicUsize::new(0),
            paused_at: AtomicUsize::new(NO_PAUSE),
            flags: AtomicU8::new(STATE_NONE),
            timers: BaseSpinLock::new(TimeTimers::default()),
        }
    }

    #[inline(always)]
    fn is_slow(&self) -> bool {
        self.flags.load(Ordering::Relaxed) & SLOW_FLAG != 0
    }

    fn pause_locked(&self) {
        self.paused_at
            .store(current_ticks() as usize, Ordering::Relaxed);
    }

    fn resume_locked(&self) {
        let start = self.paused_at.load(Ordering::Relaxed);
        if start != NO_PAUSE {
            self.paused_at.store(NO_PAUSE, Ordering::Relaxed);
            let now = current_ticks() as usize;
            let off = self.off_cpu_ns.load(Ordering::Relaxed);
            self.off_cpu_ns
                .store(off + (now - start), Ordering::Relaxed);
        }
    }

    pub(super) fn pause(&self) {
        if !self.is_slow() {
            self.paused_at
                .store(current_ticks() as usize, Ordering::Relaxed);
            return;
        }
        let _guard = self.timers.lock();
        self.pause_locked();
    }

    pub(super) fn resume(&self) {
        if !self.is_slow() {
            let start = self.paused_at.load(Ordering::Relaxed);
            if start != NO_PAUSE {
                self.paused_at.store(NO_PAUSE, Ordering::Relaxed);
                let now = current_ticks() as usize;
                let last = self.last_wall_ns.load(Ordering::Relaxed);
                self.last_wall_ns
                    .store(last + (now - start), Ordering::Relaxed);
            }
            return;
        }
        let _guard = self.timers.lock();
        self.resume_locked();
    }

    /// Returns the current user time and system time as a tuple of `TimeValue`.
    pub fn output(&self) -> (TimeValue, TimeValue) {
        let utime = time_value_from_nanos(ticks_to_nanos(
            self.utime_ns.load(Ordering::Relaxed) as u64
        ) as usize);
        let stime = time_value_from_nanos(ticks_to_nanos(
            self.stime_ns.load(Ordering::Relaxed) as u64
        ) as usize);
        (utime, stime)
    }

    /// Accounts the elapsed user interval and enters kernel state.
    #[inline(always)]
    pub(super) fn charge_user_fast(&self) -> Option<usize> {
        let flags = self.flags.load(Ordering::Relaxed);
        if flags & SLOW_FLAG != 0 {
            return None;
        }
        let now_ns = current_ticks() as usize;
        let delta = now_ns - self.last_wall_ns.load(Ordering::Relaxed);
        self.last_wall_ns.store(now_ns, Ordering::Relaxed);
        self.flags.store(STATE_KERNEL, Ordering::Relaxed);
        let total = self.utime_ns.load(Ordering::Relaxed) + delta;
        self.utime_ns.store(total, Ordering::Relaxed);
        Some(delta)
    }

    /// Accounts the elapsed kernel interval and returns to user state.
    #[inline(always)]
    pub(super) fn charge_system_fast(&self) -> Option<usize> {
        let flags = self.flags.load(Ordering::Relaxed);
        if flags & SLOW_FLAG != 0 {
            return None;
        }
        let now_ns = current_ticks() as usize;
        let delta = now_ns - self.last_wall_ns.load(Ordering::Relaxed);
        self.last_wall_ns.store(now_ns, Ordering::Relaxed);
        self.flags.store(STATE_USER, Ordering::Relaxed);
        let total = self.stime_ns.load(Ordering::Relaxed) + delta;
        self.stime_ns.store(total, Ordering::Relaxed);
        Some(delta)
    }

    /// Updates timers and returns the user and system time charged this tick.
    fn poll(&self, timers: &mut TimeTimers, emitter: impl FnMut(Signo)) -> (usize, usize) {
        let now_ns = current_ticks() as usize;
        // The real-time alarm worker may also sample a sleeping thread.
        let paused = self.paused_at.load(Ordering::Relaxed);
        if paused != NO_PAUSE {
            self.paused_at.store(now_ns, Ordering::Relaxed);
            let off = self.off_cpu_ns.load(Ordering::Relaxed);
            self.off_cpu_ns
                .store(off + (now_ns - paused), Ordering::Relaxed);
        }
        let elapsed = now_ns - self.last_wall_ns.load(Ordering::Relaxed);
        let off = self.off_cpu_ns.load(Ordering::Relaxed);
        self.off_cpu_ns.store(0, Ordering::Relaxed);
        let delta = elapsed - off;
        let flags = self.flags.load(Ordering::Relaxed);
        let state = TimerState::from_u8(flags & STATE_MASK);
        let charged = match state {
            TimerState::User => {
                let total = self.utime_ns.load(Ordering::Relaxed) + delta;
                self.utime_ns.store(total, Ordering::Relaxed);
                (delta, 0)
            }
            TimerState::Kernel => {
                let total = self.stime_ns.load(Ordering::Relaxed) + delta;
                self.stime_ns.store(total, Ordering::Relaxed);
                (0, delta)
            }
            TimerState::None => (0, 0),
        };
        if timers.itimers_active {
            let delta_ns = ticks_to_nanos(delta as u64) as usize;
            let elapsed_ns = ticks_to_nanos(elapsed as u64) as usize;
            timers.poll_itimers(state, delta_ns, elapsed_ns, emitter);
        }
        self.last_wall_ns.store(now_ns, Ordering::Relaxed);
        charged
    }

    /// Accounts a trap span whose exit half was deferred to the next trap
    /// entry. The span before `user_end_tick` ran with the stored state, and
    /// the span after it ran in user space. Leaves the state in kernel mode
    /// for the trap being entered.
    #[inline(always)]
    fn poll_deferred_inner(
        &self,
        user_end_tick: usize,
        timers: Option<&mut TimeTimers>,
        mut emitter: impl FnMut(Signo),
    ) -> (usize, usize) {
        let now = current_ticks() as usize;
        // The real-time alarm worker may also sample a sleeping thread.
        let paused = self.paused_at.load(Ordering::Relaxed);
        if paused != NO_PAUSE {
            self.paused_at.store(now, Ordering::Relaxed);
            let off = self.off_cpu_ns.load(Ordering::Relaxed);
            self.off_cpu_ns.store(
                off.saturating_add(now.saturating_sub(paused)),
                Ordering::Relaxed,
            );
        }
        let elapsed = now.saturating_sub(self.last_wall_ns.load(Ordering::Relaxed));
        let off = self.off_cpu_ns.load(Ordering::Relaxed);
        self.off_cpu_ns.store(0, Ordering::Relaxed);
        let delta = elapsed.saturating_sub(off);
        // Time from leaving the kernel to this trap ran in user mode. Any
        // off-CPU time happened while the kernel span was still open (a
        // blocking syscall or scheduler preemption), so it is already removed
        // from `delta`; clamping keeps the split consistent under preemption.
        let user_span = now.saturating_sub(user_end_tick).min(elapsed);
        let flags = self.flags.load(Ordering::Relaxed);
        let state = TimerState::from_u8(flags & STATE_MASK);
        let charged = match state {
            TimerState::User => {
                let total = self.utime_ns.load(Ordering::Relaxed) + delta;
                self.utime_ns.store(total, Ordering::Relaxed);
                (delta, 0)
            }
            TimerState::None => (0, 0),
            TimerState::Kernel => {
                let user = user_span.min(delta);
                let kernel = delta - user;
                let u_total = self.utime_ns.load(Ordering::Relaxed) + user;
                let s_total = self.stime_ns.load(Ordering::Relaxed) + kernel;
                self.utime_ns.store(u_total, Ordering::Relaxed);
                self.stime_ns.store(s_total, Ordering::Relaxed);
                (user, kernel)
            }
        };
        if let Some(timers) = timers
            && timers.itimers_active
        {
            if matches!(state, TimerState::Kernel) {
                let kernel_wall = elapsed.saturating_sub(user_span);
                let delta_ns = ticks_to_nanos(charged.1 as u64) as usize;
                let elapsed_ns = ticks_to_nanos(kernel_wall as u64) as usize;
                timers.poll_itimers(state, delta_ns, elapsed_ns, &mut emitter);
            } else {
                let delta_ns = ticks_to_nanos(charged.0 as u64) as usize;
                let elapsed_ns = ticks_to_nanos(elapsed as u64) as usize;
                timers.poll_itimers(state, delta_ns, elapsed_ns, &mut emitter);
            }
        }
        self.set_state(TimerState::Kernel);
        self.last_wall_ns.store(now, Ordering::Relaxed);
        charged
    }

    /// Updates the timer state.
    pub fn set_state(&self, state: TimerState) {
        let flags = self.flags.load(Ordering::Relaxed);
        self.flags
            .store((flags & !STATE_MASK) | state as u8, Ordering::Relaxed);
    }

    /// Sets the interval timer of the specified type with the given interval
    /// and remaining time.
    fn set_itimer(
        &self,
        ty: ITimerType,
        interval_ns: usize,
        remained_ns: usize,
    ) -> (TimeValue, TimeValue) {
        let mut timers = self.timers.lock();
        // Publish slow mode before renewing the alarm entry so the alarm task
        // can never sample concurrently with the unlocked fast path.
        let flags = self.flags.load(Ordering::Relaxed);
        self.flags.store(flags | SLOW_FLAG, Ordering::Release);
        timers.set_itimer(ty, interval_ns, remained_ns)
    }

    /// Gets the current interval and remaining time.
    pub fn get_itimer(&self, ty: ITimerType) -> (TimeValue, TimeValue) {
        self.timers.lock().get_itimer(ty)
    }
}

impl Thread {
    pub(crate) fn cpu_times(&self) -> (TimeValue, TimeValue) {
        self.time.output()
    }

    pub(crate) fn get_itimer(&self, ty: ITimerType) -> (TimeValue, TimeValue) {
        self.time.get_itimer(ty)
    }

    pub(crate) fn set_itimer(
        &self,
        ty: ITimerType,
        interval_ns: usize,
        remained_ns: usize,
    ) -> (TimeValue, TimeValue) {
        let _preempt = kernel_guard::NoPreempt::new();
        self.time.set_itimer(ty, interval_ns, remained_ns)
    }

    pub(crate) fn has_active_itimers(&self) -> bool {
        self.time.timers.lock().itimers_active
    }

    #[inline(always)]
    pub(super) fn charge_system_fast(&self) -> Option<usize> {
        self.time.charge_system_fast()
    }

    #[inline(always)]
    pub(super) fn account_time(&self, state: Option<TimerState>, expired: &mut SignalSet) {
        // Declare this first so a pending reschedule runs only after unlock.
        let _preempt;
        let mut timers = self.time.timers.lock();
        if timers.itimers_active {
            _preempt = kernel_guard::NoPreempt::new();
        }
        let (user, system) = self.time.poll(&mut timers, |signo| {
            expired.add(signo);
        });
        self.proc_data.cpu.add(user, system);
        if let Some(state) = state {
            self.time.set_state(state);
        }
    }

    #[inline(always)]
    pub(super) fn account_time_deferred(&self, user_end_tick: usize, expired: &mut SignalSet) {
        if !self.time.is_slow() {
            let (user, system) = self.time.poll_deferred_inner(user_end_tick, None, |_| {});
            self.proc_data.cpu.add(user, system);
            return;
        }
        // Declare this first so a pending reschedule runs only after unlock.
        let _preempt;
        let mut timers = self.time.timers.lock();
        if timers.itimers_active {
            _preempt = kernel_guard::NoPreempt::new();
        }
        let (user, system) =
            self.time
                .poll_deferred_inner(user_end_tick, Some(&mut timers), |signo| {
                    expired.add(signo);
                });
        drop(timers);
        self.proc_data.cpu.add(user, system);
    }
}

pub(crate) fn wake_alarms() {
    EVENT_NEW_TIMER.notify(1);
}

async fn alarm_task() {
    loop {
        listener!(EVENT_NEW_TIMER => listener);
        let mut deadline = super::posix::poll_wall();
        let mut guard = ALARM_LIST.lock();
        if let Some(entry) = guard.peek() {
            if entry.deadline <= wall_time() {
                let entry = guard.pop().unwrap();
                drop(guard);
                if let Some(task) = entry.task.upgrade() {
                    poll_timer(&task);
                }
                continue;
            }
            deadline = Some(deadline.map_or(entry.deadline, |d| d.min(entry.deadline)));
        }
        drop(guard);
        let _ = timeout_at(deadline, listener).await;
    }
}

/// Spawns the alarm task.
pub fn spawn_alarm_task() {
    info!("Initialize alarm...");
    axtask::spawn_raw(
        || block_on(alarm_task()),
        "alarm_task".to_owned(),
        axconfig::TASK_STACK_SIZE,
    );
}
