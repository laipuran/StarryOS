// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use core::{
    future::poll_fn,
    mem::{MaybeUninit, align_of, size_of},
    task::Poll,
};

use axerrno::{AxError, AxResult, LinuxError};
#[cfg(not(any(target_arch = "riscv64", target_arch = "loongarch64")))]
use axhal::asm::user_copy;
use axhal::uspace::UserContext;
use axtask::{
    current,
    future::{self, block_on},
};
use linux_raw_sys::general::{
    MINSIGSTKSZ, SI_TKILL, SI_USER, SIG_BLOCK, SIG_SETMASK, SIG_UNBLOCK, kernel_sigaction, siginfo,
    timespec,
};
use starry_process::Pid;
use starry_signal::{
    SignalAction, SignalActionFlags, SignalInfo, SignalSet, SignalStack, Signo,
    api::ProcessSignalManager,
};
use starry_vm::{VmMutPtr, VmPtr};

use crate::{
    mm::check_access,
    task::{
        AsThread, check_signals, processes, send_user_signal_to_process,
        send_user_signal_to_process_group, send_user_signal_to_thread,
    },
    time::TimeValueLike,
};

#[inline(always)]
pub(crate) fn check_sigset_size(size: usize) -> AxResult<()> {
    if size != size_of::<SignalSet>() && size != 0 {
        return Err(AxError::InvalidInput);
    }
    Ok(())
}

#[inline(always)]
fn parse_signo(signo: u32) -> AxResult<Signo> {
    let signo = u8::try_from(signo).map_err(|_| AxError::InvalidInput)?;
    Signo::from_repr(signo).ok_or(AxError::InvalidInput)
}

pub fn sys_rt_sigprocmask(
    how: i32,
    set: *const SignalSet,
    oldset: *mut SignalSet,
    sigsetsize: usize,
) -> AxResult<isize> {
    check_sigset_size(sigsetsize)?;

    let curr = current();
    let sig = &curr.as_thread().signal;
    let old = sig.blocked();

    // Snapshot the input before writing oldset: wrappers such as BusyBox
    // sigprocmask2 pass the same buffer for both pointers.
    let new = if let Some(set) = set.nullable() {
        let set = unsafe { set.vm_read_uninit()?.assume_init() };
        Some(match how as u32 {
            SIG_BLOCK => old | set,
            SIG_UNBLOCK => old & !set,
            SIG_SETMASK => set,
            _ => return Err(AxError::InvalidInput),
        })
    } else {
        None
    };

    if let Some(oldset) = oldset.nullable() {
        oldset.vm_write(old)?;
    }

    if let Some(new) = new {
        debug!("sys_rt_sigprocmask <= {new:?}");
        sig.set_blocked(new);
    }

    Ok(0)
}

#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(
    ".section .text",
    ".global __signal_copy_user_sigaction",
    ".balign 4",
    "__signal_copy_user_sigaction:",
    "1: ld t0, 0(a1)",
    "2: sd t0, 0(a0)",
    "3: ld t1, 8(a1)",
    "4: sd t1, 8(a0)",
    "5: ld t0, 16(a1)",
    "6: sd t0, 16(a0)",
    "li a0, 0",
    "ret",
    ".Lsignal_copy_user_sigaction_fault:",
    "li a0, 1",
    "ret",
    ".pushsection __ex_table, \"a\"",
    ".balign 8",
    ".quad 1b, .Lsignal_copy_user_sigaction_fault",
    ".quad 2b, .Lsignal_copy_user_sigaction_fault",
    ".quad 3b, .Lsignal_copy_user_sigaction_fault",
    ".quad 4b, .Lsignal_copy_user_sigaction_fault",
    ".quad 5b, .Lsignal_copy_user_sigaction_fault",
    ".quad 6b, .Lsignal_copy_user_sigaction_fault",
    ".popsection",
);

#[cfg(target_arch = "loongarch64")]
core::arch::global_asm!(
    ".section .text",
    ".global __signal_copy_user_sigaction",
    ".balign 4",
    "__signal_copy_user_sigaction:",
    "1: ld.d $t0, $a1, 0",
    "2: st.d $t0, $a0, 0",
    "3: ld.d $t1, $a1, 8",
    "4: st.d $t1, $a0, 8",
    "5: ld.d $t0, $a1, 16",
    "6: st.d $t0, $a0, 16",
    "li.w $a0, 0",
    "jr $ra",
    ".Lsignal_copy_user_sigaction_fault:",
    "li.w $a0, 1",
    "jr $ra",
    ".pushsection __ex_table, \"a\"",
    ".balign 8",
    ".quad 1b, .Lsignal_copy_user_sigaction_fault",
    ".quad 2b, .Lsignal_copy_user_sigaction_fault",
    ".quad 3b, .Lsignal_copy_user_sigaction_fault",
    ".quad 4b, .Lsignal_copy_user_sigaction_fault",
    ".quad 5b, .Lsignal_copy_user_sigaction_fault",
    ".quad 6b, .Lsignal_copy_user_sigaction_fault",
    ".popsection",
);

#[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
unsafe extern "C" {
    fn __signal_copy_user_sigaction(dst: *mut u8, src: *const u8) -> usize;
}

#[inline(always)]
fn try_copy_user_sigaction(dst: *mut u8, src: *const u8, len: usize) -> usize {
    #[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
    {
        let _ = len;
        unsafe { __signal_copy_user_sigaction(dst, src) }
    }
    #[cfg(not(any(target_arch = "riscv64", target_arch = "loongarch64")))]
    {
        unsafe { user_copy(dst, src, len) }
    }
}

#[inline(always)]
fn copy_user_sigaction_bytes(dst: *mut u8, src: *const u8, len: usize) -> bool {
    try_copy_user_sigaction(dst, src, len) == 0
}

fn read_user_sigaction(ptr: *const kernel_sigaction) -> AxResult<kernel_sigaction> {
    let start = ptr as usize;
    if start & (align_of::<kernel_sigaction>() - 1) != 0 {
        return Err(AxError::BadAddress);
    }
    check_access(start, size_of::<kernel_sigaction>())?;
    let mut value = MaybeUninit::<kernel_sigaction>::uninit();
    // SAFETY: the region was checked above and the copy is bounded by its size.
    if !copy_user_sigaction_bytes(
        value.as_mut_ptr().cast(),
        start as _,
        size_of::<kernel_sigaction>(),
    ) {
        return Err(AxError::BadAddress);
    }
    // SAFETY: `kernel_sigaction` accepts any bit pattern.
    Ok(unsafe { value.assume_init() })
}

#[inline]
fn kernel_sigaction_same(a: &kernel_sigaction, b: &kernel_sigaction) -> bool {
    #[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
    {
        let flags_mask = SignalActionFlags::all().bits() as core::ffi::c_ulong;
        a.sa_handler_kernel.map_or(0, |f| f as usize)
            == b.sa_handler_kernel.map_or(0, |f| f as usize)
            && (a.sa_flags & flags_mask) == (b.sa_flags & flags_mask)
            && a.sa_mask.sig[0] == b.sa_mask.sig[0]
    }
    #[cfg(not(any(target_arch = "riscv64", target_arch = "loongarch64")))]
    {
        let len = size_of::<kernel_sigaction>();
        // SAFETY: `kernel_sigaction` is a plain C struct with one word per field.
        unsafe {
            core::slice::from_raw_parts((a as *const kernel_sigaction).cast::<u8>(), len)
                == core::slice::from_raw_parts((b as *const kernel_sigaction).cast::<u8>(), len)
        }
    }
}

fn write_user_sigaction(
    ptr: *mut kernel_sigaction,
    value: *const kernel_sigaction,
) -> AxResult<()> {
    let start = ptr as usize;
    if start & (align_of::<kernel_sigaction>() - 1) != 0 {
        return Err(AxError::BadAddress);
    }
    check_access(start, size_of::<kernel_sigaction>())?;
    // SAFETY: the region was checked above and the source is valid for its size.
    if !copy_user_sigaction_bytes(start as _, value.cast(), size_of::<kernel_sigaction>()) {
        return Err(AxError::BadAddress);
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn replace_sigaction(
    signal: &ProcessSignalManager,
    signo: Signo,
    action: SignalAction,
) -> kernel_sigaction {
    let mut actions = signal.actions.lock();
    let old = actions[signo];
    if !old.same(&action) {
        actions.set_action(signo, action);
    }
    (&old).into()
}

pub fn sys_rt_sigaction(
    signo: u32,
    act: *const kernel_sigaction,
    oldact: *mut kernel_sigaction,
    sigsetsize: usize,
) -> AxResult<isize> {
    check_sigset_size(sigsetsize)?;

    let signo = parse_signo(signo)?;
    if matches!(signo, Signo::SIGKILL | Signo::SIGSTOP) {
        return Err(AxError::InvalidInput);
    }

    let curr = current();
    let signal = &curr.as_thread().proc_data.signal;
    let old_fallback;
    let old_ptr = match signal.fast_kernel_action_ptr(signo) {
        Some(ptr) => ptr,
        None => {
            old_fallback = signal.fast_kernel_action(signo);
            &old_fallback as *const kernel_sigaction
        }
    };
    // Preserve the historical same-buffer behavior: the old action is written
    // before the new one is read from the act pointer.
    if let Some(oldact) = oldact.nullable() {
        write_user_sigaction(oldact, old_ptr)?;
    }
    let Some(act) = act.nullable() else {
        return Ok(0);
    };
    let new_kaction = read_user_sigaction(act)?;
    if unsafe { kernel_sigaction_same(&new_kaction, &*old_ptr) } {
        return Ok(0);
    }

    let current_old = replace_sigaction(signal, signo, SignalAction::from(new_kaction));
    if let Some(oldact) = oldact.nullable()
        && unsafe { !kernel_sigaction_same(&current_old, &*old_ptr) }
    {
        write_user_sigaction(oldact, &current_old as *const kernel_sigaction)?;
    }
    Ok(0)
}

pub fn sys_rt_sigpending(set: *mut SignalSet, sigsetsize: usize) -> AxResult<isize> {
    check_sigset_size(sigsetsize)?;
    set.vm_write(current().as_thread().signal.pending())?;
    Ok(0)
}

fn make_siginfo(signo: u32, code: i32) -> AxResult<Option<SignalInfo>> {
    if signo == 0 {
        return Ok(None);
    }
    let signo = parse_signo(signo)?;
    Ok(Some(SignalInfo::new_user(
        signo,
        code,
        current().as_thread().proc_data.proc.pid(),
    )))
}

pub fn sys_kill(pid: i32, signo: u32) -> AxResult<isize> {
    if pid > 0 && signo != 0 {
        let parsed = parse_signo(signo)?;
        let curr = current();
        let thr = curr.as_thread();
        let proc_data = &thr.proc_data;
        if pid as Pid == proc_data.proc.pid() && parsed != Signo::SIGCONT {
            if proc_data.signal.fast_ignored(parsed) {
                return Ok(0);
            }
            if !proc_data.proc.is_init()
                && proc_data.signal.thread_count() == 1
                && !thr.signal.signal_blocked(parsed)
                && !thr.signal.may_have_pending()
                && !proc_data.signal.may_have_pending()
                && thr
                    .signal
                    .try_store_direct_signal(parsed, SI_USER as _, proc_data.proc.pid())
            {
                curr.interrupt();
                return Ok(0);
            }
        }
    }
    kill_generic(pid, signo)
}

#[cold]
#[inline(never)]
fn kill_generic(pid: i32, signo: u32) -> AxResult<isize> {
    let sig = make_siginfo(signo, SI_USER as _)?;

    match pid {
        1.. => {
            send_user_signal_to_process(pid as _, sig)?;
        }
        0 => {
            let pgid = current().as_thread().proc_data.proc.group().pgid();
            send_user_signal_to_process_group(pgid, sig)?;
        }
        -1 => {
            let curr_pid = current().as_thread().proc_data.proc.pid();
            if let Some(sig) = sig {
                for proc_data in processes() {
                    // POSIX.1 requires that kill(-1,sig) send sig to all processes that
                    //    the calling process may send signals to, except possibly for some
                    //    implementation-defined system processes.  Linux allows a process
                    //    to signal itself, but on Linux the call kill(-1,sig) does not
                    //    signal the calling process.
                    if proc_data.proc.is_init() || proc_data.proc.pid() == curr_pid {
                        continue;
                    }
                    let _ = send_user_signal_to_process(proc_data.proc.pid(), Some(sig.clone()));
                }
            }
        }
        ..-1 => {
            send_user_signal_to_process_group((-pid) as Pid, sig)?;
        }
    }
    Ok(0)
}

pub fn sys_tkill(tid: Pid, signo: u32) -> AxResult<isize> {
    let sig = make_siginfo(signo, SI_TKILL)?;
    send_user_signal_to_thread(None, tid, sig)?;
    Ok(0)
}

pub fn sys_tgkill(tgid: Pid, tid: Pid, signo: u32) -> AxResult<isize> {
    let sig = make_siginfo(signo, SI_TKILL)?;
    send_user_signal_to_thread(Some(tgid), tid, sig)?;
    Ok(0)
}

pub(crate) fn make_queue_signal_info(
    tgid: Pid,
    signo: u32,
    sig: *const SignalInfo,
) -> AxResult<Option<SignalInfo>> {
    if signo == 0 {
        return Ok(None);
    }

    let signo = parse_signo(signo)?;
    let mut sig = unsafe { sig.vm_read_uninit()?.assume_init() };
    sig.set_signo(signo);
    if sig.code() == linux_raw_sys::general::SI_TIMER {
        // Only kernel-created timer signals may acknowledge a generation.
        sig.0
            .__bindgen_anon_1
            .__bindgen_anon_1
            ._sifields
            ._timer
            ._sys_private = 0;
    }
    if current().as_thread().proc_data.proc.pid() != tgid
        && (sig.code() >= 0 || sig.code() == SI_TKILL)
    {
        return Err(AxError::OperationNotPermitted);
    }
    Ok(Some(sig))
}

pub fn sys_rt_sigqueueinfo(
    tgid: Pid,
    signo: u32,
    sig: *const SignalInfo,
    sigsetsize: usize,
) -> AxResult<isize> {
    check_sigset_size(sigsetsize)?;

    let sig = make_queue_signal_info(tgid, signo, sig)?;
    send_user_signal_to_process(tgid, sig)?;
    Ok(0)
}

pub fn sys_rt_tgsigqueueinfo(
    tgid: Pid,
    tid: Pid,
    signo: u32,
    sig: *const SignalInfo,
    sigsetsize: usize,
) -> AxResult<isize> {
    check_sigset_size(sigsetsize)?;

    let sig = make_queue_signal_info(tgid, signo, sig)?;
    send_user_signal_to_thread(Some(tgid), tid, sig)?;
    Ok(0)
}

pub fn sys_rt_sigreturn(uctx: &mut UserContext) -> AxResult<isize> {
    let curr = current();
    let signal = &curr.as_thread().signal;
    signal.block_next_signal();
    signal.restore(uctx);
    Ok(uctx.retval() as isize)
}

pub fn sys_rt_sigtimedwait(
    uctx: &mut UserContext,
    set: *const SignalSet,
    info: *mut siginfo,
    timeout: *const timespec,
    sigsetsize: usize,
) -> AxResult<Option<isize>> {
    check_sigset_size(sigsetsize)?;

    let set = unsafe { set.vm_read_uninit()?.assume_init() };

    let timeout = if let Some(ts) = timeout.nullable() {
        let ts = unsafe { ts.vm_read_uninit()?.assume_init() };
        Some(ts.try_into_time_value()?)
    } else {
        None
    };

    debug!("sys_rt_sigtimedwait => set = {set:?}, timeout = {timeout:?}");

    let curr = current();
    let thr = curr.as_thread();
    let signal = &thr.signal;

    let old_blocked = signal.blocked();
    signal.set_blocked(old_blocked & !set);

    uctx.set_retval(-LinuxError::EINTR.code() as usize);
    let fut = poll_fn(|cx| {
        loop {
            if let Some(sig) = thr.dequeue_signal(&set) {
                signal.set_blocked(old_blocked);
                return Poll::Ready(Some(sig));
            }
            if check_signals(thr, uctx, Some(old_blocked)) {
                return Poll::Ready(None);
            }
            // A ready interrupt can have arrived after checking pending signals.
            if curr.poll_interrupt(cx).is_pending() {
                return Poll::Pending;
            }
        }
    });

    let Ok(sig) = block_on(future::timeout(timeout, fut)) else {
        // Timeout
        signal.set_blocked(old_blocked);
        return Err(AxError::WouldBlock);
    };
    let Some(sig) = sig else {
        // The saved context already contains EINTR. Keep the live handler registers.
        return Ok(None);
    };

    if let Some(info) = info.nullable() {
        info.vm_write(sig.0)?;
    }

    Ok(Some(sig.signo() as _))
}

pub fn sys_rt_sigsuspend(
    uctx: &mut UserContext,
    set: *const SignalSet,
    sigsetsize: usize,
) -> AxResult<()> {
    check_sigset_size(sigsetsize)?;

    let curr = current();
    let thr = curr.as_thread();

    let set = unsafe { set.vm_read_uninit()?.assume_init() };
    let old_blocked = thr.signal.set_blocked(set);

    // sigsuspend always returns -EINTR when a signal is caught
    // We set this in uctx before check_signals so it's saved in SignalFrame
    uctx.set_retval(-LinuxError::EINTR.code() as usize);

    block_on(poll_fn(|cx| {
        loop {
            if check_signals(thr, uctx, Some(old_blocked)) {
                return Poll::Ready(());
            }
            if curr.poll_interrupt(cx).is_pending() {
                return Poll::Pending;
            }
        }
    }));

    Ok(())
}

pub fn sys_sigaltstack(ss: *const SignalStack, old_ss: *mut SignalStack) -> AxResult<isize> {
    let curr = current();
    let sig = &curr.as_thread().signal;

    if let Some(old_ss) = old_ss.nullable() {
        old_ss.vm_write(sig.stack())?;
    }

    if let Some(ss) = ss.nullable() {
        let ss = unsafe { ss.vm_read_uninit()?.assume_init() };
        if ss.size <= MINSIGSTKSZ as usize {
            return Err(AxError::NoMemory);
        }
        sig.set_stack(ss);
    }
    Ok(0)
}
