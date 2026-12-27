// Modified by Team 又是内核 (2026) from axtask 0.3.0-preview.2 (crates.io).
//! Task APIs for multi-task configuration.

use alloc::{
    string::String,
    sync::{Arc, Weak},
};

use kernel_guard::NoPreemptIrqSave;

pub(crate) use crate::run_queue::{current_run_queue, select_run_queue};
#[doc(cfg(all(feature = "multitask", feature = "task-ext")))]
#[cfg(feature = "task-ext")]
pub use crate::task::{AxTaskExt, TaskExt};
#[doc(cfg(all(feature = "multitask", feature = "irq")))]
#[cfg(feature = "irq")]
pub use crate::timers::register_timer_callback;
#[doc(cfg(feature = "multitask"))]
pub use crate::{
    task::{CurrentTask, TaskId, TaskInner, TaskState},
    wait_queue::WaitQueue,
};

/// The reference type of a task.
pub type AxTaskRef = Arc<AxTask>;

/// The weak reference type of a task.
pub type WeakAxTaskRef = Weak<AxTask>;

/// The wrapper type for [`cpumask::CpuMask`] with SMP configuration.
pub type AxCpuMask = cpumask::CpuMask<{ axconfig::plat::MAX_CPU_NUM }>;

cfg_if::cfg_if! {
    if #[cfg(feature = "sched-rr")] {
        // Round-robin quantum in milliseconds, converted to timer ticks.
        const TIME_SLICE_MS: usize = 100;
        const TIME_SLICE_TICKS: usize =
            (axconfig::TICKS_PER_SEC as usize * TIME_SLICE_MS).div_ceil(1000);
        const MAX_TIME_SLICE: usize = if TIME_SLICE_TICKS == 0 {
            1
        } else {
            TIME_SLICE_TICKS
        };
        pub(crate) type AxTask = axsched::RRTask<TaskInner, MAX_TIME_SLICE>;
        pub(crate) type Scheduler = axsched::RRScheduler<TaskInner, MAX_TIME_SLICE>;
    } else if #[cfg(feature = "sched-cfs")] {
        pub(crate) type AxTask = axsched::CFSTask<TaskInner>;
        pub(crate) type Scheduler = axsched::CFScheduler<TaskInner>;
    } else {
        // If no scheduler features are set, use FIFO as the default.
        pub(crate) type AxTask = axsched::FifoTask<TaskInner>;
        pub(crate) type Scheduler = axsched::FifoScheduler<TaskInner>;
    }
}

#[cfg(feature = "preempt")]
struct KernelGuardIfImpl;

#[cfg(feature = "preempt")]
#[crate_interface::impl_interface]
impl kernel_guard::KernelGuardIf for KernelGuardIfImpl {
    fn disable_preempt() {
        if let Some(curr) = current_may_uninit() {
            curr.disable_preempt();
        }
    }

    fn enable_preempt() {
        if let Some(curr) = current_may_uninit() {
            curr.enable_preempt(true);
        }
    }
}

/// Gets the current task, or returns [`None`] if the current task is not
/// initialized.
pub fn current_may_uninit() -> Option<CurrentTask> {
    CurrentTask::try_get()
}

/// Gets the current task.
///
/// # Panics
///
/// Panics if the current task is not initialized.
pub fn current() -> CurrentTask {
    CurrentTask::get()
}

/// Drops tasks that exited on the current CPU and are no longer referenced.
///
/// Called by wait paths so the reaping work stays on the waiter instead of
/// requiring an extra scheduling round trip through the GC task.
pub fn reap_exited_tasks() {
    crate::run_queue::reap_exited_tasks_on_current_cpu();
}

/// Initializes the task scheduler (for the primary CPU).
pub fn init_scheduler() {
    info!("Initialize scheduling...");

    // Initialize the run queue.
    crate::run_queue::init();

    info!("  use {} scheduler.", Scheduler::scheduler_name());
}

pub(crate) fn cpu_mask_full() -> AxCpuMask {
    use spin::Lazy;

    static CPU_MASK_FULL: Lazy<AxCpuMask> = Lazy::new(|| {
        let cpu_num = axhal::cpu_num();
        let mut cpumask = AxCpuMask::new();
        for cpu_id in 0..cpu_num {
            cpumask.set(cpu_id, true);
        }
        cpumask
    });

    *CPU_MASK_FULL
}

/// Initializes the task scheduler for secondary CPUs.
pub fn init_scheduler_secondary() {
    crate::run_queue::init_secondary();
}

/// Handles periodic timer ticks for the task manager.
///
/// For example, advance scheduler states, checks timed events, etc.
#[cfg(feature = "irq")]
#[doc(cfg(feature = "irq"))]
pub fn on_timer_tick() {
    use kernel_guard::NoOp;
    let woke = crate::timers::check_events();
    // Since irq and preemption are both disabled here,
    // we can get current run queue with the default `kernel_guard::NoOp`.
    current_run_queue::<NoOp>().scheduler_timer_tick();
    #[cfg(feature = "preempt")]
    if woke {
        current().set_preempt_pending(true);
    }
    #[cfg(not(feature = "preempt"))]
    let _ = woke;
}

/// Handles a one-shot timer interrupt armed for a task deadline.
///
/// Unlike a periodic tick, this does not advance scheduler time slices, but a
/// successfully woken task must still be scheduled without waiting for the
/// next tick.
#[cfg(feature = "irq")]
#[doc(cfg(feature = "irq"))]
pub fn on_timer_event() {
    let woke = crate::future::check_timer_events();
    #[cfg(feature = "preempt")]
    if woke {
        current().set_preempt_pending(true);
    }
    #[cfg(not(feature = "preempt"))]
    let _ = woke;
}

/// Registers the platform hook used to pull the hardware timer earlier when a
/// new deadline is added before the currently armed timer event.
#[cfg(feature = "irq")]
#[doc(cfg(feature = "irq"))]
pub fn register_timer_rearm_hook(hook: fn(u64)) {
    crate::future::register_rearm_hook(hook);
}

/// Returns the earliest pending timer deadline in monotonic nanoseconds.
#[cfg(feature = "irq")]
#[doc(cfg(feature = "irq"))]
pub fn next_timer_deadline_ns() -> Option<u64> {
    crate::future::next_deadline_ns()
}

/// Adds the given task to the run queue, returns the task reference.
pub fn spawn_task(task: TaskInner) -> AxTaskRef {
    let task_ref = task.into_arc();
    select_run_queue::<NoPreemptIrqSave>(&task_ref).add_task(task_ref.clone());
    task_ref
}

/// Spawns a new task with the given parameters.
///
/// Returns the task reference.
pub fn spawn_raw<F>(f: F, name: String, stack_size: usize) -> AxTaskRef
where
    F: FnOnce() + Send + 'static,
{
    spawn_task(TaskInner::new(f, name, stack_size))
}

/// Spawns a new task with the given name and the default stack size ([`axconfig::TASK_STACK_SIZE`]).
///
/// Returns the task reference.
pub fn spawn_with_name<F>(f: F, name: String) -> AxTaskRef
where
    F: FnOnce() + Send + 'static,
{
    spawn_raw(f, name, axconfig::TASK_STACK_SIZE)
}

/// Spawns a new task with the default parameters.
///
/// The default task name is an empty string. The default task stack size is
/// [`axconfig::TASK_STACK_SIZE`].
///
/// Returns the task reference.
pub fn spawn<F>(f: F) -> AxTaskRef
where
    F: FnOnce() + Send + 'static,
{
    spawn_with_name(f, String::new())
}

/// Set the priority for current task.
///
/// The range of the priority is dependent on the underlying scheduler. For
/// example, in the [CFS] scheduler, the priority is the nice value, ranging from
/// -20 to 19.
///
/// Returns `true` if the priority is set successfully.
///
/// [CFS]: https://en.wikipedia.org/wiki/Completely_Fair_Scheduler
pub fn set_priority(prio: isize) -> bool {
    current_run_queue::<NoPreemptIrqSave>().set_current_priority(prio)
}

/// Set the affinity for the current task.
/// [`AxCpuMask`] is used to specify the CPU affinity.
/// Returns `true` if the affinity is set successfully.
///
/// TODO: support set the affinity for other tasks.
pub fn set_current_affinity(cpumask: AxCpuMask) -> bool {
    if cpumask.is_empty() {
        false
    } else {
        let curr = current().clone();

        curr.set_cpumask(cpumask);
        // After setting the affinity, we need to check if current cpu matches
        // the affinity. If not, we need to migrate the task to the correct CPU.
        #[cfg(feature = "smp")]
        if !cpumask.get(axhal::percpu::this_cpu_id()) {
            const MIGRATION_TASK_STACK_SIZE: usize = 4096;
            // Spawn a new migration task for migrating.
            let migration_task = TaskInner::new(
                move || crate::run_queue::migrate_entry(curr),
                "migration-task".into(),
                MIGRATION_TASK_STACK_SIZE,
            )
            .into_arc();

            // Migrate the current task to the correct CPU using the migration task.
            current_run_queue::<NoPreemptIrqSave>().migrate_current(migration_task);

            assert!(
                cpumask.get(axhal::percpu::this_cpu_id()),
                "Migration failed"
            );
        }
        true
    }
}

/// Current task gives up the CPU time voluntarily, and switches to another
/// ready task.
pub fn yield_now() {
    current_run_queue::<NoPreemptIrqSave>().yield_current()
}

/// Current task is going to sleep for the given duration.
///
/// If the feature `irq` is not enabled, it uses busy-wait instead.
pub fn sleep(dur: core::time::Duration) {
    sleep_until(axhal::time::wall_time() + dur);
}

/// Current task is going to sleep, it will be woken up at the given deadline.
///
/// If the feature `irq` is not enabled, it uses busy-wait instead.
pub fn sleep_until(deadline: axhal::time::TimeValue) {
    #[cfg(feature = "irq")]
    crate::future::block_on(crate::future::sleep_until(deadline));
    #[cfg(not(feature = "irq"))]
    axhal::time::busy_wait_until(deadline);
}

/// Exits the current task.
pub fn exit(exit_code: i32) -> ! {
    current_run_queue::<NoPreemptIrqSave>().exit_current(exit_code)
}

/// The idle task routine.
///
/// It runs an infinite loop that keeps calling [`yield_now()`].
pub fn run_idle() -> ! {
    loop {
        crate::run_queue::reap_exited_tasks_on_current_cpu();
        yield_now();
        #[cfg(all(
            feature = "irq",
            any(target_arch = "loongarch64", target_arch = "riscv64")
        ))]
        if matches!(
            axconfig::PLATFORM,
            "loongarch64-qemu-virt" | "riscv64-qemu-virt"
        ) && crate::future::poll_idle_timers()
        {
            core::hint::spin_loop();
            continue;
        }
        trace!("idle task: waiting for IRQs...");
        #[cfg(all(
            feature = "irq",
            feature = "preempt",
            any(target_arch = "loongarch64", target_arch = "riscv64")
        ))]
        if matches!(
            axconfig::PLATFORM,
            "loongarch64-qemu-virt" | "riscv64-qemu-virt"
        ) {
            // Close the lost-wakeup window between the ready check above and
            // halting: with IRQs disabled, consume any recorded wake and only
            // halt when none is pending. On these QEMU targets a pending
            // enabled interrupt still wakes the wait instruction while IRQs are
            // masked, and the interrupt is taken after the guard drops.
            let guard = kernel_guard::NoPreemptIrqSave::new();
            if !crate::current().take_preempt_pending() {
                axhal::asm::wait_for_irqs_masked();
            }
            drop(guard);
        } else {
            axhal::asm::wait_for_irqs();
        }
        #[cfg(not(all(
            feature = "irq",
            feature = "preempt",
            any(target_arch = "loongarch64", target_arch = "riscv64")
        )))]
        {
            #[cfg(feature = "irq")]
            axhal::asm::wait_for_irqs();
        }
    }
}
