// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use axhal::{
    time::current_ticks,
    uspace::{ExceptionKind, ReturnReason, UserContext},
};
use axtask::TaskInner;
use starry_process::Pid;
use starry_signal::{SignalInfo, Signo};
use starry_vm::{VmMutPtr, VmPtr};

use super::{
    AsThread, TimerState, account_kernel_entry, account_user_return, check_signals,
    raise_signal_fatal, set_thread_timer_state, set_thread_timer_state_deferred,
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
            loop {
                let reason = uctx.run();

                if let Some(user_end_tick) = deferred_user_end.take() {
                    set_thread_timer_state_deferred(&curr, thr, user_end_tick);
                } else {
                    account_kernel_entry(&curr, thr);
                }

                match reason {
                    ReturnReason::Syscall => handle_syscall(&mut uctx, thr),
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

                // Only rt_sigreturn sets this flag; the unchecked-load fast
                // path makes the check cheap enough to keep on every trap.
                let unblock = thr.signal.unblock_next_signal();
                let mut exited = thr.pending_exit();
                if !unblock && !exited {
                    // A group exit may have queued SIGKILL while this thread
                    // woke its joiner. Never re-enter do_exit after teardown.
                    while check_signals(thr, &mut uctx, None) {
                        exited = thr.pending_exit();
                        if exited {
                            break;
                        }
                    }
                }
                if exited {
                    break;
                }

                if !thr.proc_data.cpu.has_active_cpu_timers()
                    && let Some(system) = thr.charge_system_fast()
                {
                    // The lockless fast path has no TimeManager lock to elide;
                    // charge the kernel span immediately and keep timer-capable
                    // threads on the deferred path below.
                    thr.proc_data.cpu.add_system(system);
                } else if super::timer::itimers_armed() || thr.proc_data.cpu.has_active_cpu_timers()
                {
                    account_user_return(&curr, thr);
                } else {
                    deferred_user_end = Some(current_ticks() as usize);
                }
                curr.clear_interrupt();
            }
            if let Some(user_end_tick) = deferred_user_end {
                set_thread_timer_state_deferred(&curr, thr, user_end_tick);
            }
        },
        name.into(),
        crate::config::KERNEL_STACK_SIZE,
    )
}
