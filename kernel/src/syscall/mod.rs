// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
pub(crate) mod acct;
mod fs;
mod io_mpx;
mod ipc;
mod mm;
mod net;
mod resources;
mod signal;
mod sync;
mod sys;
mod task;
mod time;

use axerrno::{AxError, LinuxError};
use axhal::uspace::UserContext;
#[cfg(target_arch = "x86_64")]
use linux_raw_sys::general::timeval;
use linux_raw_sys::general::{__kernel_fd_set, timespec};
use syscalls::Sysno;

pub use self::{
    fs::*, io_mpx::*, ipc::*, mm::*, net::*, resources::*, signal::*, sync::*, sys::*, task::*,
    time::*,
};
use crate::task::Thread;

#[inline(always)]
pub fn handle_syscall(uctx: &mut UserContext, thr: &Thread) {
    #[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
    {
        const SYS_READ: usize = Sysno::read as usize;
        const SYS_WRITE: usize = Sysno::write as usize;
        const SYS_LSEEK: usize = Sysno::lseek as usize;
        const SYS_PREAD64: usize = Sysno::pread64 as usize;
        const SYS_PWRITE64: usize = Sysno::pwrite64 as usize;
        const SYS_READV: usize = Sysno::readv as usize;
        const SYS_WRITEV: usize = Sysno::writev as usize;
        const SYS_PREADV: usize = Sysno::preadv as usize;
        const SYS_PWRITEV: usize = Sysno::pwritev as usize;
        const SYS_PREADV2: usize = Sysno::preadv2 as usize;
        const SYS_PWRITEV2: usize = Sysno::pwritev2 as usize;
        const SYS_BIND: usize = Sysno::bind as usize;
        const SYS_CONNECT: usize = Sysno::connect as usize;
        const SYS_LISTEN: usize = Sysno::listen as usize;
        const SYS_SHUTDOWN: usize = Sysno::shutdown as usize;
        const SYS_GETSOCKNAME: usize = Sysno::getsockname as usize;
        const SYS_GETPEERNAME: usize = Sysno::getpeername as usize;
        const SYS_SENDTO: usize = Sysno::sendto as usize;
        const SYS_RECVFROM: usize = Sysno::recvfrom as usize;
        const SYS_SENDMSG: usize = Sysno::sendmsg as usize;
        const SYS_RECVMSG: usize = Sysno::recvmsg as usize;
        const SYS_GETSOCKOPT: usize = Sysno::getsockopt as usize;
        const SYS_SETSOCKOPT: usize = Sysno::setsockopt as usize;
        const SYS_CLOCK_GETTIME: usize = Sysno::clock_gettime as usize;

        let sysno = uctx.sysno();
        #[cfg(debug_assertions)]
        trace!("Syscall sysno={sysno:#x}");
        let result = match sysno {
            SYS_READ => sys_read(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
            SYS_WRITE => sys_write(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
            SYS_LSEEK => sys_lseek(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
            SYS_PREAD64 => sys_pread64(
                thr,
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
            ),
            SYS_PWRITE64 => sys_pwrite64(
                thr,
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
            ),
            SYS_READV => sys_readv(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
            SYS_WRITEV => sys_writev(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
            SYS_PREADV => sys_preadv(
                thr,
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
            ),
            SYS_PWRITEV => sys_pwritev(
                thr,
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
            ),
            SYS_PREADV2 => sys_preadv2(
                thr,
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
                uctx.arg4() as _,
            ),
            SYS_PWRITEV2 => sys_pwritev2(
                thr,
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
                uctx.arg4() as _,
            ),
            SYS_BIND => sys_bind(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
            SYS_CONNECT => sys_connect(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
            SYS_LISTEN => sys_listen(uctx.arg0() as _, uctx.arg1() as _),
            SYS_SHUTDOWN => sys_shutdown(uctx.arg0() as _, uctx.arg1() as _),
            SYS_GETSOCKNAME => {
                sys_getsockname(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2().into())
            }
            SYS_GETPEERNAME => {
                sys_getpeername(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2().into())
            }
            SYS_SENDTO => sys_sendto(
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
                uctx.arg4().into(),
                uctx.arg5() as _,
            ),
            SYS_RECVFROM => sys_recvfrom(
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
                uctx.arg4().into(),
                uctx.arg5().into(),
            ),
            SYS_SENDMSG => sys_sendmsg(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
            SYS_RECVMSG => sys_recvmsg(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
            SYS_GETSOCKOPT => sys_getsockopt(
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3().into(),
                uctx.arg4().into(),
            ),
            SYS_SETSOCKOPT => sys_setsockopt(
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3().into(),
                uctx.arg4() as _,
            ),
            SYS_CLOCK_GETTIME => sys_clock_gettime(uctx.arg0() as _, uctx.arg1() as _),
            _ => return handle_ext_syscall(uctx, thr),
        };
        #[cfg(debug_assertions)]
        debug!("Syscall {sysno} return {result:?}");
        uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
    }
    #[cfg(not(any(target_arch = "riscv64", target_arch = "loongarch64")))]
    handle_other_syscall(uctx, thr);
}

#[inline(never)]
fn handle_other_syscall(uctx: &mut UserContext, thr: &Thread) {
    crate::file::clear_current_fd_cache();
    #[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
    match uctx.sysno() {
        143 => {
            let result = sys_setregid(uctx.arg0() as _, uctx.arg1() as _);
            uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
            return;
        }
        148 => {
            let result = sys_getresuid(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _);
            uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
            return;
        }
        437 => {
            let result = sys_openat2(
                uctx.arg0() as _,
                uctx.arg1() as _,
                uctx.arg2() as _,
                uctx.arg3() as _,
            );
            uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
            return;
        }
        150 => {
            let result = sys_getresgid(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _);
            uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
            return;
        }
        _ => {}
    }

    let Some(sysno) = Sysno::new(uctx.sysno()) else {
        warn!("Invalid syscall number: {}", uctx.sysno());
        uctx.set_retval(-LinuxError::ENOSYS.code() as _);
        return;
    };

    #[cfg(debug_assertions)]
    trace!("Syscall {sysno:?}");

    let result = match sysno {
        // fs ctl
        Sysno::ioctl => sys_ioctl(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::chdir => sys_chdir(uctx.arg0() as _),
        Sysno::fchdir => sys_fchdir(uctx.arg0() as _),
        Sysno::chroot => sys_chroot(uctx.arg0() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::mkdir => sys_mkdir(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::mkdirat => sys_mkdirat(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::mknod => sys_mknod(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::mknodat => sys_mknodat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::getdents64 => sys_getdents64(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::link => sys_link(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::linkat => sys_linkat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::rmdir => sys_rmdir(uctx.arg0() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::unlink => sys_unlink(uctx.arg0() as _),
        Sysno::unlinkat => sys_unlinkat(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::getcwd => sys_getcwd(uctx.arg0() as _, uctx.arg1() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::symlink => sys_symlink(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::symlinkat => sys_symlinkat(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::rename => sys_rename(uctx.arg0() as _, uctx.arg1() as _),
        #[cfg(not(target_arch = "riscv64"))]
        Sysno::renameat => sys_renameat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::renameat2 => sys_renameat2(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::sync => sys_sync(),
        Sysno::syncfs => sys_syncfs(uctx.arg0() as _),

        // file ops
        #[cfg(target_arch = "x86_64")]
        Sysno::chown => sys_chown(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::lchown => sys_lchown(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::fchown => sys_fchown(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::fchownat => sys_fchownat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::chmod => sys_chmod(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::fchmod => sys_fchmod(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::fchmodat | Sysno::fchmodat2 => sys_fchmodat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::readlink => sys_readlink(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::readlinkat => sys_readlinkat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::utime => sys_utime(uctx.arg0() as _, uctx.arg1() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::utimes => sys_utimes(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::utimensat => sys_utimensat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),

        // fd ops
        #[cfg(target_arch = "x86_64")]
        Sysno::open => sys_open(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::openat => sys_openat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::close => sys_close(uctx.arg0() as _),
        Sysno::close_range => sys_close_range(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::dup => sys_dup(uctx.arg0() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::dup2 => sys_dup2(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::dup3 => sys_dup3(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::fcntl => sys_fcntl(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::flock => sys_flock(uctx.arg0() as _, uctx.arg1() as _),

        // io
        Sysno::read => sys_read(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::readv => sys_readv(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::write => sys_write(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::writev => sys_writev(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::lseek => sys_lseek(thr, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::truncate => sys_truncate(uctx.arg0().into(), uctx.arg1() as _),
        Sysno::ftruncate => sys_ftruncate(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::fallocate => sys_fallocate(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::fsync => sys_fsync(uctx.arg0() as _),
        Sysno::fdatasync => sys_fdatasync(uctx.arg0() as _),
        Sysno::fadvise64 => sys_fadvise64(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::pread64 => sys_pread64(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::pwrite64 => sys_pwrite64(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::preadv => sys_preadv(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::pwritev => sys_pwritev(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::preadv2 => sys_preadv2(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::pwritev2 => sys_pwritev2(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::sendfile => sys_sendfile(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::copy_file_range => sys_copy_file_range(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
            uctx.arg5() as _,
        ),
        Sysno::splice => sys_splice(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
            uctx.arg5() as _,
        ),

        // io mpx
        #[cfg(target_arch = "x86_64")]
        Sysno::poll => sys_poll(uctx.arg0().into(), uctx.arg1() as _, uctx.arg2() as _),
        Sysno::ppoll => sys_ppoll(
            uctx.arg0().into(),
            uctx.arg1() as _,
            uctx.arg2().into(),
            uctx.arg3().into(),
            uctx.arg4() as _,
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::select => sys_select(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as *mut __kernel_fd_set,
            uctx.arg2() as *mut __kernel_fd_set,
            uctx.arg3() as *mut __kernel_fd_set,
            uctx.arg4() as *const timeval,
        ),
        Sysno::pselect6 => sys_pselect6(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as *mut __kernel_fd_set,
            uctx.arg2() as *mut __kernel_fd_set,
            uctx.arg3() as *mut __kernel_fd_set,
            uctx.arg4() as *const timespec,
            uctx.arg5() as *const SignalSetWithSize,
        ),
        Sysno::epoll_create1 => sys_epoll_create1(uctx.arg0() as _),
        Sysno::epoll_ctl => sys_epoll_ctl(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3().into(),
        ),
        Sysno::epoll_pwait => sys_epoll_pwait(
            uctx.arg0() as _,
            uctx.arg1().into(),
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4().into(),
            uctx.arg5() as _,
        ),
        Sysno::epoll_pwait2 => sys_epoll_pwait2(
            uctx.arg0() as _,
            uctx.arg1().into(),
            uctx.arg2() as _,
            uctx.arg3().into(),
            uctx.arg4().into(),
            uctx.arg5() as _,
        ),

        // fs mount
        Sysno::mount => sys_mount(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ) as _,
        Sysno::umount2 => sys_umount2(uctx.arg0() as _, uctx.arg1() as _) as _,
        Sysno::fsopen => sys_fsopen(uctx.arg0() as _, uctx.arg1() as u32),
        Sysno::fsconfig => sys_fsconfig(
            uctx.arg0() as _,
            uctx.arg1() as u32,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::fspick => sys_fspick(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as u32),
        Sysno::open_tree => sys_open_tree(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as u32),

        // pipe
        Sysno::pipe2 => sys_pipe2(uctx.arg0() as _, uctx.arg1() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::pipe => sys_pipe2(uctx.arg0() as _, 0),

        // event
        Sysno::eventfd2 => sys_eventfd2(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::timerfd_create => sys_timerfd_create(uctx.arg0() as _, uctx.arg1() as _),

        // pidfd
        Sysno::pidfd_open => sys_pidfd_open(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::pidfd_getfd => sys_pidfd_getfd(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::pidfd_send_signal => sys_pidfd_send_signal(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),

        // memfd
        Sysno::memfd_create => sys_memfd_create(uctx.arg0().into(), uctx.arg1() as _),

        // fs stat
        #[cfg(target_arch = "x86_64")]
        Sysno::stat => sys_stat(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::fstat => sys_fstat(thr, uctx.arg0() as _, uctx.arg1() as _),
        #[cfg(target_arch = "x86_64")]
        Sysno::lstat => sys_lstat(uctx.arg0() as _, uctx.arg1() as _),
        #[cfg(any(target_arch = "x86_64", target_arch = "riscv64"))]
        Sysno::newfstatat => sys_fstatat(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        #[cfg(not(any(target_arch = "x86_64", target_arch = "riscv64")))]
        Sysno::fstatat => sys_fstatat(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::statx => sys_statx(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::access => sys_access(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::faccessat => sys_faccessat2(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _, 0),
        Sysno::faccessat2 => sys_faccessat2(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::statfs => sys_statfs(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::fstatfs => sys_fstatfs(uctx.arg0() as _, uctx.arg1() as _),

        // extended attributes
        Sysno::setxattr => sys_setxattr(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::lsetxattr => sys_lsetxattr(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::fsetxattr => sys_fsetxattr(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::getxattr => sys_getxattr(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::lgetxattr => sys_lgetxattr(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::fgetxattr => sys_fgetxattr(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::listxattr => sys_listxattr(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::llistxattr => sys_llistxattr(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::flistxattr => sys_flistxattr(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::removexattr => sys_removexattr(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::lremovexattr => sys_lremovexattr(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::fremovexattr => sys_fremovexattr(uctx.arg0() as _, uctx.arg1() as _),

        // mm
        Sysno::brk => sys_brk(uctx.arg0() as _),
        Sysno::mmap => sys_mmap(
            uctx.arg0(),
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
            uctx.arg5() as _,
        ),
        Sysno::munmap => sys_munmap(uctx.arg0(), uctx.arg1() as _),
        Sysno::mprotect => sys_mprotect(uctx.arg0(), uctx.arg1() as _, uctx.arg2() as _),
        Sysno::mincore => sys_mincore(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::mremap => sys_mremap(
            uctx.arg0(),
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::madvise => sys_madvise(uctx.arg0(), uctx.arg1() as _, uctx.arg2() as _),
        Sysno::msync => sys_msync(uctx.arg0(), uctx.arg1() as _, uctx.arg2() as _),
        Sysno::mlock => sys_mlock(uctx.arg0(), uctx.arg1() as _),
        Sysno::mlock2 => sys_mlock2(uctx.arg0(), uctx.arg1() as _, uctx.arg2() as _),

        // task info
        Sysno::getpid => sys_getpid(),
        Sysno::getppid => sys_getppid(),
        Sysno::gettid => sys_gettid(),
        Sysno::getrusage => sys_getrusage(uctx.arg0() as _, uctx.arg1() as _),

        // task sched
        Sysno::sched_yield => sys_sched_yield(),
        Sysno::nanosleep => sys_nanosleep(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::clock_nanosleep => sys_clock_nanosleep(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::sched_getaffinity => {
            sys_sched_getaffinity(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _)
        }
        Sysno::sched_setaffinity => {
            sys_sched_setaffinity(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _)
        }
        Sysno::sched_getscheduler => sys_sched_getscheduler(uctx.arg0() as _),
        Sysno::sched_setscheduler => {
            sys_sched_setscheduler(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _)
        }
        Sysno::sched_getparam => sys_sched_getparam(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::getpriority => sys_getpriority(uctx.arg0() as _, uctx.arg1() as _),

        // task ops
        Sysno::execve => sys_execve(uctx, uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::set_tid_address => sys_set_tid_address(uctx.arg0()),
        #[cfg(target_arch = "x86_64")]
        Sysno::arch_prctl => sys_arch_prctl(uctx, uctx.arg0() as _, uctx.arg1() as _),
        Sysno::prctl => sys_prctl(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::prlimit64 => sys_prlimit64(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::getrlimit => sys_getrlimit(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::setrlimit => sys_setrlimit(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::capget => sys_capget(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::capset => sys_capset(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::umask => sys_umask(uctx.arg0() as _),
        Sysno::setreuid => sys_setreuid(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::setresuid => sys_setresuid(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::setresgid => sys_setresgid(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::get_mempolicy => sys_get_mempolicy(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),

        // task management
        Sysno::clone => sys_clone(
            uctx,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2(),
            uctx.arg3(),
            uctx.arg4(),
        ),
        Sysno::clone3 => sys_clone3(
            uctx,
            uctx.arg0() as _, // args_ptr
            uctx.arg1() as _, // args_size
        ),
        #[cfg(target_arch = "x86_64")]
        Sysno::fork => sys_fork(uctx),
        Sysno::exit => sys_exit(uctx.arg0() as _),
        Sysno::exit_group => sys_exit_group(uctx.arg0() as _),
        Sysno::wait4 => sys_waitpid(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::waitid => sys_waitid(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::getsid => sys_getsid(uctx.arg0() as _),
        Sysno::setsid => sys_setsid(),
        Sysno::getpgid => sys_getpgid(uctx.arg0() as _),
        Sysno::setpgid => sys_setpgid(uctx.arg0() as _, uctx.arg1() as _),

        // signal
        Sysno::rt_sigprocmask => sys_rt_sigprocmask(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::rt_sigaction => sys_rt_sigaction(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::rt_sigpending => sys_rt_sigpending(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::rt_sigreturn => sys_rt_sigreturn(uctx),
        Sysno::rt_sigtimedwait => match sys_rt_sigtimedwait(
            uctx,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ) {
            Ok(Some(signo)) => Ok(signo),
            Ok(None) => return,
            Err(err) => Err(err),
        },
        Sysno::rt_sigsuspend => match sys_rt_sigsuspend(uctx, uctx.arg0() as _, uctx.arg1() as _) {
            Ok(()) => return,
            Err(err) => Err(err),
        },
        Sysno::kill => sys_kill(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::tkill => sys_tkill(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::tgkill => sys_tgkill(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::rt_sigqueueinfo => sys_rt_sigqueueinfo(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::rt_tgsigqueueinfo => sys_rt_tgsigqueueinfo(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::sigaltstack => sys_sigaltstack(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::futex => sys_futex(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
            uctx.arg5() as _,
        ),
        Sysno::get_robust_list => {
            sys_get_robust_list(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _)
        }
        Sysno::set_robust_list => sys_set_robust_list(uctx.arg0() as _, uctx.arg1() as _),

        // sys
        Sysno::getuid => sys_getuid(),
        Sysno::geteuid => sys_geteuid(),
        Sysno::getgid => sys_getgid(),
        Sysno::getegid => sys_getegid(),
        Sysno::setuid => sys_setuid(uctx.arg0() as _),
        Sysno::setgid => sys_setgid(uctx.arg0() as _),
        Sysno::setfsuid => sys_setfsuid(uctx.arg0() as _),
        Sysno::setfsgid => sys_setfsgid(uctx.arg0() as _),
        Sysno::reboot => sys_reboot(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::getgroups => sys_getgroups(uctx.arg0() as i32, uctx.arg1() as _),
        Sysno::setgroups => sys_setgroups(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::uname => sys_uname(uctx.arg0() as _),
        Sysno::sysinfo => sys_sysinfo(uctx.arg0() as _),
        Sysno::syslog => sys_syslog(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::getrandom => sys_getrandom(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::seccomp => sys_seccomp(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        #[cfg(target_arch = "riscv64")]
        Sysno::riscv_flush_icache => sys_riscv_flush_icache(),

        // sync
        Sysno::membarrier => sys_membarrier(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),

        Sysno::acct => acct::sys_acct(uctx.arg0() as _),

        // time
        Sysno::timer_create => {
            crate::task::posix::create(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _)
        }
        Sysno::timer_settime => crate::task::posix::set(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::timer_gettime => crate::task::posix::get(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::timer_getoverrun => crate::task::posix::overrun(uctx.arg0() as _),
        Sysno::timer_delete => crate::task::posix::delete(uctx.arg0() as _),
        Sysno::gettimeofday => sys_gettimeofday(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::times => sys_times(uctx.arg0() as _),
        Sysno::clock_gettime => sys_clock_gettime(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::clock_settime => sys_clock_settime(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::clock_getres => sys_clock_getres(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::clock_adjtime => sys_clock_adjtime(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::adjtimex => sys_adjtimex(uctx.arg0() as _),
        Sysno::getitimer => sys_getitimer(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::setitimer => sys_setitimer(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),

        // msg
        Sysno::msgget => sys_msgget(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::msgsnd => sys_msgsnd(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::msgrcv => sys_msgrcv(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        Sysno::msgctl => sys_msgctl(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::mq_notify => sys_mq_notify(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::semget => sys_semget(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::semctl => sys_semctl(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        Sysno::semop => sys_semop(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::semtimedop => sys_semtimedop(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),

        // shm
        Sysno::shmget => sys_shmget(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::shmat => sys_shmat(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::shmctl => sys_shmctl(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2().into()),
        Sysno::shmdt => sys_shmdt(uctx.arg0() as _),

        // net
        Sysno::socket => sys_socket(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        Sysno::socketpair => sys_socketpair(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3().into(),
        ),
        Sysno::bind => sys_bind(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
        Sysno::connect => sys_connect(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
        Sysno::getsockname => {
            sys_getsockname(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2().into())
        }
        Sysno::getpeername => {
            sys_getpeername(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2().into())
        }
        Sysno::listen => sys_listen(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::accept => sys_accept(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2().into()),
        Sysno::accept4 => sys_accept4(
            uctx.arg0() as _,
            uctx.arg1().into(),
            uctx.arg2().into(),
            uctx.arg3() as _,
        ),
        Sysno::shutdown => sys_shutdown(uctx.arg0() as _, uctx.arg1() as _),
        Sysno::sendto => sys_sendto(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4().into(),
            uctx.arg5() as _,
        ),
        Sysno::recvfrom => sys_recvfrom(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4().into(),
            uctx.arg5().into(),
        ),
        Sysno::sendmsg => sys_sendmsg(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
        Sysno::recvmsg => sys_recvmsg(uctx.arg0() as _, uctx.arg1().into(), uctx.arg2() as _),
        Sysno::getsockopt => sys_getsockopt(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3().into(),
            uctx.arg4().into(),
        ),
        Sysno::setsockopt => sys_setsockopt(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3().into(),
            uctx.arg4() as _,
        ),

        // signal file descriptors
        Sysno::signalfd4 => sys_signalfd4(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2(),
            uctx.arg3() as _,
        ),

        // dummy fds
        Sysno::inotify_init1 => sys_inotify_init1(uctx.arg0() as u32),
        Sysno::fanotify_init => sys_fanotify_init(uctx.arg0() as u32, uctx.arg1() as u32),
        Sysno::userfaultfd | Sysno::perf_event_open | Sysno::memfd_secret => sys_dummy_fd(sysno),

        _ => {
            warn!("Unimplemented syscall: {sysno}");
            Err(AxError::Unsupported)
        }
    };
    #[cfg(debug_assertions)]
    debug!("Syscall {sysno} return {result:?}");

    let restart_wait = matches!(sysno, Sysno::wait4 | Sysno::waitid)
        && matches!(&result, Err(AxError::Interrupted))
        && crate::task::should_restart_syscall();
    let wait_pid = uctx.arg0();
    uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
    if restart_wait {
        // Restore arg0 (also the return register) and rewind so sigreturn
        // re-executes the wait syscall when the handler requested SA_RESTART.
        uctx.set_arg0(wait_pid);
        #[cfg(target_arch = "x86_64")]
        let syscall_instruction_len = 2;
        #[cfg(not(target_arch = "x86_64"))]
        let syscall_instruction_len = 4;
        let restart_ip = uctx.ip() - syscall_instruction_len;
        uctx.set_ip(restart_ip);
    }
}

#[cfg(any(target_arch = "riscv64", target_arch = "loongarch64"))]
#[inline(never)]
fn handle_ext_syscall(uctx: &mut UserContext, thr: &Thread) {
    const SYS_GETPID: usize = Sysno::getpid as usize;
    const SYS_GETPPID: usize = Sysno::getppid as usize;
    const SYS_GETTID: usize = Sysno::gettid as usize;
    const SYS_FSTAT: usize = Sysno::fstat as usize;
    const SYS_STATX: usize = Sysno::statx as usize;
    const SYS_OPENAT: usize = Sysno::openat as usize;
    const SYS_CLOSE: usize = Sysno::close as usize;
    const SYS_UNLINKAT: usize = Sysno::unlinkat as usize;
    const SYS_PSELECT6: usize = Sysno::pselect6 as usize;
    const SYS_FUTEX: usize = Sysno::futex as usize;
    const SYS_CLONE: usize = Sysno::clone as usize;
    const SYS_EXIT: usize = Sysno::exit as usize;
    const SYS_EXIT_GROUP: usize = Sysno::exit_group as usize;
    const SYS_SET_TID_ADDRESS: usize = Sysno::set_tid_address as usize;
    const SYS_SET_ROBUST_LIST: usize = Sysno::set_robust_list as usize;
    const SYS_MMAP: usize = Sysno::mmap as usize;
    const SYS_MUNMAP: usize = Sysno::munmap as usize;
    const SYS_MPROTECT: usize = Sysno::mprotect as usize;
    const SYS_BRK: usize = Sysno::brk as usize;
    const SYS_NANOSLEEP: usize = Sysno::nanosleep as usize;
    const SYS_CLOCK_NANOSLEEP: usize = Sysno::clock_nanosleep as usize;
    const SYS_SCHED_SETSCHEDULER: usize = Sysno::sched_setscheduler as usize;
    const SYS_SCHED_GETPARAM: usize = Sysno::sched_getparam as usize;
    #[cfg(target_arch = "riscv64")]
    const SYS_STATAT: usize = Sysno::newfstatat as usize;
    #[cfg(target_arch = "loongarch64")]
    const SYS_STATAT: usize = Sysno::fstatat as usize;

    let nr = uctx.sysno();
    // fd-mutating calls handled on this fast path must invalidate the
    // per-thread owner-only fd cache, matching handle_other_syscall().
    if nr == SYS_OPENAT || nr == SYS_CLOSE {
        crate::file::clear_current_fd_cache();
    }
    let result = match nr {
        SYS_GETPID => Ok(thr.proc_data.proc.pid() as isize),
        SYS_GETPPID => thr
            .proc_data
            .proc
            .parent_pid()
            .ok_or(AxError::NoSuchProcess)
            .map(|pid| pid as isize),
        SYS_GETTID => Ok(thr.tid() as isize),
        SYS_FSTAT => sys_fstat(thr, uctx.arg0() as _, uctx.arg1() as _),
        SYS_STATAT => sys_fstatat(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        SYS_STATX => sys_statx(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
        ),
        SYS_OPENAT => sys_openat(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        SYS_CLOSE => sys_close(uctx.arg0() as _),
        SYS_UNLINKAT => sys_unlinkat(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _),
        SYS_PSELECT6 => sys_pselect6(
            thr,
            uctx.arg0() as _,
            uctx.arg1() as *mut __kernel_fd_set,
            uctx.arg2() as *mut __kernel_fd_set,
            uctx.arg3() as *mut __kernel_fd_set,
            uctx.arg4() as *const timespec,
            uctx.arg5() as *const SignalSetWithSize,
        ),
        SYS_FUTEX => sys_futex(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
            uctx.arg5() as _,
        ),
        SYS_CLONE => sys_clone(
            uctx,
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2(),
            uctx.arg3(),
            uctx.arg4(),
        ),
        SYS_EXIT => sys_exit(uctx.arg0() as _),
        SYS_EXIT_GROUP => sys_exit_group(uctx.arg0() as _),
        SYS_SET_TID_ADDRESS => sys_set_tid_address(uctx.arg0()),
        SYS_SET_ROBUST_LIST => sys_set_robust_list(uctx.arg0() as _, uctx.arg1() as _),
        SYS_MMAP => sys_mmap(
            uctx.arg0(),
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
            uctx.arg4() as _,
            uctx.arg5() as _,
        ),
        SYS_MUNMAP => sys_munmap(uctx.arg0(), uctx.arg1() as _),
        SYS_MPROTECT => sys_mprotect(uctx.arg0(), uctx.arg1() as _, uctx.arg2() as _),
        SYS_BRK => sys_brk(uctx.arg0() as _),
        SYS_NANOSLEEP => sys_nanosleep(uctx.arg0() as _, uctx.arg1() as _),
        SYS_CLOCK_NANOSLEEP => sys_clock_nanosleep(
            uctx.arg0() as _,
            uctx.arg1() as _,
            uctx.arg2() as _,
            uctx.arg3() as _,
        ),
        SYS_SCHED_SETSCHEDULER => {
            sys_sched_setscheduler(uctx.arg0() as _, uctx.arg1() as _, uctx.arg2() as _)
        }
        SYS_SCHED_GETPARAM => sys_sched_getparam(uctx.arg0() as _, uctx.arg1() as _),
        _ => return handle_other_syscall(uctx, thr),
    };
    uctx.set_retval(result.unwrap_or_else(|err| -LinuxError::from(err).code() as _) as _);
}
