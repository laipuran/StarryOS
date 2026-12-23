//! Time management module.

use alloc::{borrow::ToOwned, collections::binary_heap::BinaryHeap, sync::Arc};
use core::{mem, time::Duration};

use axhal::time::{NANOS_PER_SEC, TimeValue, monotonic_time_nanos, wall_time};
use axtask::{
    WeakAxTaskRef, current,
    future::{block_on, timeout_at},
};
use event_listener::{Event, listener};
use kspin::SpinNoIrq;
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
#[derive(Debug)]
pub enum TimerState {
    /// Fallback state.
    None,
    /// The timer is running in user space.
    User,
    /// The timer is running in kernel space.
    Kernel,
}

// TODO(mivik): preempting does not change the timer state currently
/// A manager for time-related operations.
pub struct TimeManager {
    utime_ns: usize,
    stime_ns: usize,
    last_wall_ns: usize,
    paused_at: Option<usize>,
    off_cpu_ns: usize,
    state: TimerState,
    itimers: [ITimer; 3],
    itimers_active: bool,
}

impl Default for TimeManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeManager {
    pub(crate) fn new() -> Self {
        Self {
            utime_ns: 0,
            stime_ns: 0,
            last_wall_ns: 0,
            paused_at: None,
            off_cpu_ns: 0,
            state: TimerState::None,
            itimers: Default::default(),
            itimers_active: false,
        }
    }

    pub(super) fn pause(&mut self) {
        self.paused_at = Some(monotonic_time_nanos() as usize);
    }

    pub(super) fn resume(&mut self) {
        if let Some(start) = self.paused_at.take() {
            self.off_cpu_ns += monotonic_time_nanos() as usize - start;
        }
    }

    /// Returns the current user time and system time as a tuple of `TimeValue`.
    pub fn output(&self) -> (TimeValue, TimeValue) {
        let utime = time_value_from_nanos(self.utime_ns);
        let stime = time_value_from_nanos(self.stime_ns);
        (utime, stime)
    }

    /// Updates timers and returns the user and system time charged this tick.
    fn poll(&mut self, emitter: impl FnMut(Signo)) -> (usize, usize) {
        let now_ns = monotonic_time_nanos() as usize;
        // The real-time alarm worker may also sample a sleeping thread.
        if let Some(start) = &mut self.paused_at {
            self.off_cpu_ns += now_ns - mem::replace(start, now_ns);
        }
        let elapsed = now_ns - self.last_wall_ns;
        let delta = elapsed - mem::take(&mut self.off_cpu_ns);
        let charged = match self.state {
            TimerState::User => {
                self.utime_ns += delta;
                (delta, 0)
            }
            TimerState::Kernel => {
                self.stime_ns += delta;
                (0, delta)
            }
            TimerState::None => (0, 0),
        };
        if self.itimers_active {
            self.poll_itimers(delta, elapsed, emitter);
        }
        self.last_wall_ns = now_ns;
        charged
    }

    #[cold]
    fn poll_itimers(&mut self, delta: usize, elapsed: usize, mut emitter: impl FnMut(Signo)) {
        if matches!(self.state, TimerState::User) {
            self.update_itimer(ITimerType::Virtual, delta, &mut emitter);
        }
        if !matches!(self.state, TimerState::None) {
            self.update_itimer(ITimerType::Prof, delta, &mut emitter);
        }
        self.update_itimer(ITimerType::Real, elapsed, emitter);
    }

    /// Updates the timer state.
    pub fn set_state(&mut self, state: TimerState) {
        self.state = state;
    }

    /// Sets the interval timer of the specified type with the given interval
    /// and remaining time.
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
        self.itimers_active = self.itimers.iter().any(|timer| timer.remained_ns != 0);
        (
            time_value_from_nanos(old.interval_ns),
            time_value_from_nanos(old.remained_ns),
        )
    }

    /// Gets the current interval and remaining time.
    pub fn get_itimer(&self, ty: ITimerType) -> (TimeValue, TimeValue) {
        let itimer = &self.itimers[ty as usize];
        (
            time_value_from_nanos(itimer.interval_ns),
            time_value_from_nanos(itimer.remained_ns),
        )
    }

    fn update_itimer(&mut self, ty: ITimerType, delta: usize, mut emitter: impl FnMut(Signo)) {
        let index = ty as usize;
        if self.itimers[index].update(delta) {
            if self.itimers[index].remained_ns == 0 {
                self.itimers_active = self.itimers.iter().any(|timer| timer.remained_ns != 0);
            }
            emitter(ty.signo());
        }
    }
}

impl Thread {
    pub(crate) fn cpu_times(&self) -> (TimeValue, TimeValue) {
        self.time.lock().output()
    }

    pub(crate) fn get_itimer(&self, ty: ITimerType) -> (TimeValue, TimeValue) {
        self.time.lock().get_itimer(ty)
    }

    pub(crate) fn set_itimer(
        &self,
        ty: ITimerType,
        interval_ns: usize,
        remained_ns: usize,
    ) -> (TimeValue, TimeValue) {
        let _preempt = kernel_guard::NoPreempt::new();
        let mut time = self.time.lock();
        time.set_itimer(ty, interval_ns, remained_ns)
    }

    #[inline(always)]
    pub(super) fn account_time(&self, state: Option<TimerState>, expired: &mut SignalSet) {
        // Declare this first so a pending reschedule runs only after unlock.
        let _preempt;
        let mut time = self.time.lock();
        if time.itimers_active {
            _preempt = kernel_guard::NoPreempt::new();
        }
        let (user, system) = time.poll(|signo| {
            expired.add(signo);
        });
        self.proc_data.cpu.add(user, system);
        if let Some(state) = state {
            time.set_state(state);
        }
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
