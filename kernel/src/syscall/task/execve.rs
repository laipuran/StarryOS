use alloc::{
    string::{String, ToString},
    sync::Arc,
    vec::Vec,
};
use core::ffi::c_char;

use axerrno::{AxError, AxResult};
use axfs::FS_CONTEXT;
use axhal::uspace::UserContext;
use axtask::current;
use linux_raw_sys::general::RLIMIT_STACK;
use starry_vm::vm_load_until_nul;

use crate::{
    config::USER_HEAP_BASE,
    mm::{exec_arg_stack_limit, load_user_app, vm_load_string},
    task::AsThread,
};

fn load_exec_strings<T>(
    ptrs: Vec<T>,
    load: impl Fn(T) -> AxResult<String>,
    budget: &mut usize,
    limit: usize,
) -> AxResult<Vec<String>> {
    let mut strings = Vec::with_capacity(ptrs.len());
    for ptr in ptrs {
        let string = load(ptr)?;
        let len = string
            .len()
            .checked_add(1)
            .ok_or(AxError::ArgumentListTooLong)?;
        *budget = budget
            .checked_add(len)
            .ok_or(AxError::ArgumentListTooLong)?;
        if *budget > limit {
            return Err(AxError::ArgumentListTooLong);
        }
        strings.push(string);
    }
    Ok(strings)
}

pub fn sys_execve(
    uctx: &mut UserContext,
    path: *const c_char,
    argv: *const *const c_char,
    envp: *const *const c_char,
) -> AxResult<isize> {
    let rlimit_stack = current()
        .try_as_thread()
        .map_or(crate::config::USER_STACK_SIZE as u64, |thread| {
            thread.proc_data.rlim.read()[RLIMIT_STACK].current
        });
    let arg_limit = exec_arg_stack_limit(rlimit_stack);
    let mut budget = 0usize;

    let path = vm_load_string(path)?;

    let mut args = if argv.is_null() {
        // Handle NULL argv (treat as empty array)
        Vec::new()
    } else {
        load_exec_strings(
            vm_load_until_nul(argv)?,
            vm_load_string,
            &mut budget,
            arg_limit,
        )?
    };
    if args.is_empty() {
        // Linux adds a single empty string when argv has no entries.
        args.push("".to_string());
    }

    #[allow(unused_mut)]
    let mut envs = if envp.is_null() {
        // Handle NULL envp (treat as empty array)
        Vec::new()
    } else {
        load_exec_strings(
            vm_load_until_nul(envp)?,
            vm_load_string,
            &mut budget,
            arg_limit,
        )?
    };
    #[cfg(target_arch = "loongarch64")]
    {
        const PRELOAD: &str = "LD_PRELOAD=/var/tmp/la-sched-compat.so";
        if let Some(env) = envs.iter_mut().find(|env| env.starts_with("LD_PRELOAD=")) {
            *env = String::from(PRELOAD);
        } else {
            if envs.len() >= arg_limit {
                return Err(AxError::ArgumentListTooLong);
            }
            budget = budget.saturating_add(PRELOAD.len() + 1);
            if budget > arg_limit {
                return Err(AxError::ArgumentListTooLong);
            }
            envs.push(String::from(PRELOAD));
        }
    }

    debug!("sys_execve <= path: {path:?}, args: {args:?}, envs: {envs:?}");

    let curr = current();
    let thread = curr.as_thread();
    let proc_data = &thread.proc_data;

    if proc_data.proc.threads().len() > 1 {
        // TODO: handle multi-thread case
        error!("sys_execve: multi-thread not supported");
        return Err(AxError::WouldBlock);
    }

    let mut aspace = proc_data.aspace.lock();
    let (entry_point, user_stack_base) =
        load_user_app(&mut aspace, Some(path.as_str()), &args, &envs, true)?;
    drop(aspace);

    let loc = FS_CONTEXT.lock().resolve(&path)?;
    curr.set_name(&loc.name());

    *proc_data.exe_path.write() = loc.absolute_path()?.to_string();
    *proc_data.cmdline.write() = Arc::new(args);

    proc_data.set_heap_top(USER_HEAP_BASE);

    crate::task::posix::clear(proc_data);
    *proc_data.signal.actions.lock() = Default::default();

    // Clear set_child_tid after exec since the original address is no longer valid
    thread.set_clear_child_tid(0);

    // Exec must not close descriptors in another task's shared table.
    let files = thread.unshare_fd_table();
    let mut fd_table = files.write();
    let cloexec_fds = fd_table
        .ids()
        .filter(|it| fd_table.get(*it).unwrap().cloexec)
        .collect::<Vec<_>>();
    for fd in cloexec_fds {
        fd_table.remove(fd).unwrap().close();
    }
    drop(fd_table);

    uctx.set_ip(entry_point.as_usize());
    uctx.set_sp(user_stack_base.as_usize());
    proc_data.mark_exec();
    Ok(0)
}
