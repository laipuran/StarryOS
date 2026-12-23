use axhal::{
    time::monotonic_time_nanos,
    uspace::{ExceptionKind, ReturnReason, UserContext},
};
use axtask::TaskInner;
use starry_process::Pid;
use starry_signal::{SignalInfo, Signo};
use starry_vm::{VmMutPtr, VmPtr};
use syscalls::Sysno;

use super::{
    AsThread, TimerState, check_signals, raise_signal_fatal, set_thread_timer_state,
    set_thread_timer_state_deferred, unblock_next_signal,
};
use crate::syscall::handle_syscall;

/// Create a new user task.
pub fn new_user_task(name: &str, mut uctx: UserContext, set_child_tid: usize) -> TaskInner {
    TaskInner::new(
        move || {
            let curr = axtask::current();
            let thr = curr.as_thread();

            if let Some(tid) = (set_child_tid as *mut Pid).nullable() {
                tid.vm_write(thr.tid()).ok();
            }

            info!("Enter user space: ip={:#x}, sp={:#x}", uctx.ip(), uctx.sp());

            set_thread_timer_state(&curr, thr, TimerState::User);
            let mut deferred_user_end = None;
            while !thr.pending_exit() {
                let reason = uctx.run();
                // Only rt_sigreturn marks the next signal check to be skipped.
                let is_sigreturn = matches!(reason, ReturnReason::Syscall)
                    && uctx.sysno() == Sysno::rt_sigreturn as usize;

                if let Some(user_end_ns) = deferred_user_end.take() {
                    set_thread_timer_state_deferred(&curr, thr, user_end_ns);
                } else {
                    set_thread_timer_state(&curr, thr, TimerState::Kernel);
                }

                match reason {
                    ReturnReason::Syscall => handle_syscall(&mut uctx),
                    ReturnReason::PageFault(addr, flags) => {
                        if !thr.proc_data.aspace.lock().handle_page_fault(addr, flags) {
                            info!(
                                "{:?}: segmentation fault at {:#x} {:?}",
                                thr.proc_data.proc, addr, flags
                            );
                            raise_signal_fatal(SignalInfo::new_kernel(Signo::SIGSEGV))
                                .expect("Failed to send SIGSEGV");
                        }
                    }
                    ReturnReason::Interrupt => {}
                    #[allow(unused_labels)]
                    ReturnReason::Exception(exc_info) => 'exc: {
                        // TODO: detailed handling
                        let signo = match exc_info.kind() {
                            ExceptionKind::Misaligned => {
                                #[cfg(target_arch = "loongarch64")]
                                if unsafe { uctx.emulate_unaligned() }.is_ok() {
                                    break 'exc;
                                }
                                Signo::SIGBUS
                            }
                            ExceptionKind::Breakpoint => Signo::SIGTRAP,
                            ExceptionKind::IllegalInstruction => Signo::SIGILL,
                            _ => Signo::SIGTRAP,
                        };
                        raise_signal_fatal(SignalInfo::new_kernel(signo))
                            .expect("Failed to send SIGTRAP");
                    }
                    r => {
                        warn!("Unexpected return reason: {r:?}");
                        raise_signal_fatal(SignalInfo::new_kernel(Signo::SIGSEGV))
                            .expect("Failed to send SIGSEGV");
                    }
                }

                if !is_sigreturn || !unblock_next_signal() {
                    // A group exit may have queued SIGKILL while this thread
                    // woke its joiner. Never re-enter do_exit after teardown.
                    while !thr.pending_exit() && check_signals(thr, &mut uctx, None) {}
                }
                if thr.pending_exit() {
                    break;
                }

                if super::timer::itimers_armed() || thr.proc_data.cpu.has_active_cpu_timers() {
                    set_thread_timer_state(&curr, thr, TimerState::User);
                } else {
                    deferred_user_end = Some(monotonic_time_nanos() as usize);
                }
                curr.clear_interrupt();
            }
            if let Some(user_end_ns) = deferred_user_end {
                set_thread_timer_state_deferred(&curr, thr, user_end_ns);
            }
        },
        name.into(),
        crate::config::KERNEL_STACK_SIZE,
    )
}
