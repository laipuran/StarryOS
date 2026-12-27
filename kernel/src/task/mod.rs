// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
//! User task management.

mod futex;
mod ops;
pub(crate) mod posix;
mod resources;
mod signal;
mod stat;
mod timer;
mod user;

use alloc::{boxed::Box, string::String, sync::Arc, vec::Vec};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU32, AtomicUsize, Ordering};

use axpoll::PollSet;
use axsync::{Mutex, spin::SpinNoIrq};
use axtask::{TaskExt, TaskInner};
use extern_trait::extern_trait;
use scope_local::{ActiveScope, Scope};
use spin::RwLock;
use starry_process::Process;
use starry_signal::{
    Signo,
    api::{ProcessSignalManager, SignalActions, ThreadSignalManager},
};

pub use self::{futex::*, ops::*, resources::*, signal::*, stat::*, timer::*, user::*};
use crate::{
    file::{FdTable, FileDescriptor},
    mm::AddrSpace,
};

/// The inner data of a thread.
pub struct Thread {
    tid: u32,
    /// The process data shared by all threads in the process.
    pub proc_data: Arc<ProcessData>,

    /// The descriptor table is shared according to CLONE_FILES, not thread group.
    files: RwLock<Option<Arc<FdTable>>>,
    /// Fast owner-side pointer to the table currently held in `files`.
    /// Only the owning task's syscalls use it; cross-task access keeps the
    /// `files` lock, and the owner updates it before/after changing `files`.
    fast_files: AtomicPtr<FdTable>,
    /// Set once the fd table is shared with another task via CLONE_FILES.
    files_shared: AtomicBool,
    /// Owner-only last fd lookup cache (valid only while `files_shared` is false).
    fd_cache_fd: AtomicI32,
    fd_cache_ptr: AtomicPtr<FileDescriptor>,

    /// The clear thread tid field
    ///
    /// See <https://manpages.debian.org/unstable/manpages-dev/set_tid_address.2.en.html#clear_child_tid>
    ///
    /// When the thread exits, the kernel clears the word at this address if it
    /// is not NULL.
    clear_child_tid: AtomicUsize,

    /// The head of the robust list
    robust_list_head: AtomicUsize,

    /// Parent-death signal configured by prctl(PR_SET_PDEATHSIG)
    pdeath_signal: AtomicU32,

    /// The thread-level signal manager
    pub signal: Arc<ThreadSignalManager>,

    /// Time accounting and timers, also read from other tasks through procfs.
    /// IRQ masking protects local accounting. Timer renewal also needs a
    /// preemption guard because it can wake the alarm worker.
    time: TimeManager,

    /// The OOM score adjustment value.
    oom_score_adj: AtomicI32,

    /// Ready to exit
    pub exit: Arc<AtomicBool>,
    /// Owner-local mirror of `exit` to avoid chasing the Arc in the hot loop.
    exit_local: AtomicBool,

    /// Self exit event
    pub exit_event: Arc<PollSet>,
}

impl Thread {
    /// Create a new [`Thread`].
    pub(crate) fn new(tid: u32, proc_data: Arc<ProcessData>, files: Arc<FdTable>) -> Box<Self> {
        let fast_files = Arc::as_ptr(&files) as *mut FdTable;
        Box::new(Thread {
            tid,
            signal: ThreadSignalManager::new(tid, proc_data.signal.clone()),
            proc_data,
            files: RwLock::new(Some(files)),
            fast_files: AtomicPtr::new(fast_files),
            files_shared: AtomicBool::new(false),
            fd_cache_fd: AtomicI32::new(i32::MIN),
            fd_cache_ptr: AtomicPtr::new(core::ptr::null_mut()),
            clear_child_tid: AtomicUsize::new(0),
            robust_list_head: AtomicUsize::new(0),
            pdeath_signal: AtomicU32::new(0),
            time: TimeManager::new(),
            exit: Arc::new(AtomicBool::new(false)),
            exit_local: AtomicBool::new(false),
            oom_score_adj: AtomicI32::new(200),
            exit_event: Arc::default(),
        })
    }

    pub(crate) fn tid(&self) -> u32 {
        self.tid
    }

    pub(crate) fn fd_table(&self) -> Arc<FdTable> {
        self.files
            .read()
            .as_ref()
            .expect("task file descriptor table was detached")
            .clone()
    }

    /// Borrow the table while preventing this task from detaching it.
    pub(crate) fn with_fd_table<T>(&self, access: impl FnOnce(&FdTable) -> T) -> Option<T> {
        let files_guard = self.files.read();
        let files = files_guard.as_ref()?;
        Some(access(files.as_ref()))
    }

    /// Expose the owner-side fd table pointer when attached.
    #[inline(always)]
    pub(crate) fn current_fd_table_ptr(&self) -> Option<&FdTable> {
        let ptr = self.fast_files.load(Ordering::Relaxed);
        if ptr.is_null() {
            None
        } else {
            // SAFETY: `files` keeps the allocation alive while attached.
            Some(unsafe { &*ptr })
        }
    }

    #[inline(always)]
    pub(crate) fn files_are_shared(&self) -> bool {
        self.files_shared.load(Ordering::Relaxed)
    }

    /// Disable the owner-only fd cache once the table becomes shared.
    pub(crate) fn mark_files_shared(&self) {
        self.files_shared.store(true, Ordering::Relaxed);
        self.clear_fd_cache();
    }

    #[inline(always)]
    pub(crate) fn clear_fd_cache(&self) {
        self.fd_cache_fd.store(i32::MIN, Ordering::Relaxed);
        self.fd_cache_ptr
            .store(core::ptr::null_mut(), Ordering::Relaxed);
    }

    #[inline(always)]
    pub(crate) fn cached_fd(&self, fd: core::ffi::c_int) -> Option<*const FileDescriptor> {
        if self.fd_cache_fd.load(Ordering::Relaxed) == fd {
            let ptr = self.fd_cache_ptr.load(Ordering::Relaxed);
            if !ptr.is_null() {
                return Some(ptr);
            }
        }
        None
    }

    #[inline(always)]
    pub(crate) fn set_cached_fd(&self, fd: core::ffi::c_int, ptr: *const FileDescriptor) {
        self.fd_cache_fd.store(fd, Ordering::Relaxed);
        self.fd_cache_ptr.store(ptr as *mut _, Ordering::Relaxed);
    }

    /// Borrow the current task's table without taking `files`' lock.
    ///
    /// The fast pointer is only used by the owner task's syscalls. Its
    /// allocation stays alive in `files` while the owner runs, and only the
    /// owner can replace/detach `files`.
    #[inline(always)]
    pub(crate) fn with_current_fd_table<T>(&self, access: impl FnOnce(&FdTable) -> T) -> Option<T> {
        let ptr = self.fast_files.load(Ordering::Relaxed);
        if ptr.is_null() {
            self.with_fd_table(access)
        } else {
            // SAFETY: non-null implies the owner task's `files` still retains
            // the table; this path only runs in the owner's syscall context.
            Some(access(unsafe { &*ptr }))
        }
    }

    /// Detach this task's file table before its exit becomes observable.
    pub(crate) fn take_fd_table(&self) -> Option<Arc<FdTable>> {
        self.fast_files
            .store(core::ptr::null_mut(), Ordering::Relaxed);
        self.clear_fd_cache();
        self.files.write().take()
    }

    pub(crate) fn unshare_fd_table(&self) -> Arc<FdTable> {
        let mut files = self.files.write();
        let files = files
            .as_mut()
            .expect("task file descriptor table was detached");
        if Arc::get_mut(files).is_none() {
            let private = files.read().clone();
            *files = Arc::new(RwLock::new(private));
        }
        let result = files.clone();
        self.fast_files
            .store(Arc::as_ptr(&result) as *mut FdTable, Ordering::Relaxed);
        self.clear_fd_cache();
        result
    }

    /// Get the clear child tid field.
    pub fn clear_child_tid(&self) -> usize {
        self.clear_child_tid.load(Ordering::Relaxed)
    }

    /// Set the clear child tid field.
    pub fn set_clear_child_tid(&self, clear_child_tid: usize) {
        self.clear_child_tid
            .store(clear_child_tid, Ordering::Relaxed);
    }

    /// Get the robust list head.
    pub fn robust_list_head(&self) -> usize {
        self.robust_list_head.load(Ordering::SeqCst)
    }

    /// Set the robust list head.
    pub fn set_robust_list_head(&self, robust_list_head: usize) {
        self.robust_list_head
            .store(robust_list_head, Ordering::SeqCst);
    }

    /// Get the parent-death signal, or zero when unset.
    pub fn pdeath_signal(&self) -> u32 {
        self.pdeath_signal.load(Ordering::SeqCst)
    }

    /// Set the parent-death signal. The caller validates the signal number.
    pub fn set_pdeath_signal(&self, signal: u32) {
        self.pdeath_signal.store(signal, Ordering::SeqCst);
    }

    /// Get the oom score adjustment value.
    pub fn oom_score_adj(&self) -> i32 {
        self.oom_score_adj.load(Ordering::SeqCst)
    }

    /// Set the oom score adjustment value.
    pub fn set_oom_score_adj(&self, value: i32) {
        self.oom_score_adj.store(value, Ordering::SeqCst);
    }

    /// Check if the thread is ready to exit.
    #[inline(always)]
    pub fn pending_exit(&self) -> bool {
        self.exit_local.load(Ordering::Relaxed)
    }

    /// Set the thread to exit.
    #[inline(always)]
    pub fn set_exit(&self) {
        self.exit_local.store(true, Ordering::Relaxed);
        self.exit.store(true, Ordering::Release);
    }
}

impl Drop for Thread {
    fn drop(&mut self) {
        // The process leader's PID remains reserved until wait reaps the zombie.
        // Other thread TIDs become reusable once their task is gone.
        if self.tid != self.proc_data.proc.pid() {
            release_pid(self.tid);
        }
    }
}

// A fixed-size descriptor table is larger than a slab allocation, so
// recycling its allocation avoids moving and freeing thousands of bytes on
// every fork/exit while the table has no live descriptors.
const FD_TABLE_POOL_MAX: usize = 4;
static FD_TABLE_POOL: SpinNoIrq<Vec<Arc<FdTable>>> = SpinNoIrq::new(Vec::new());

/// Clones a descriptor table, reusing a cleared allocation when available.
pub(crate) fn clone_fd_table(src: &FdTable) -> Arc<FdTable> {
    let pooled = FD_TABLE_POOL.lock().pop();
    if let Some(mut pooled) = pooled
        && let Some(table) = Arc::get_mut(&mut pooled)
    {
        let dst = table.get_mut();
        let src_guard = src.read();
        for id in src_guard.ids() {
            let descriptor = src_guard
                .get(id)
                .expect("assigned descriptor missing")
                .clone();
            if dst.add_at(id, descriptor).is_err() {
                panic!("descriptor pool table already full");
            }
        }
        return pooled;
    }
    Arc::new(RwLock::new(src.read().clone()))
}

/// Drops the descriptors of an unreferenced table and keeps its allocation.
pub(crate) fn recycle_fd_table(mut files: Arc<FdTable>) {
    if let Some(table) = Arc::get_mut(&mut files) {
        let dst = table.get_mut();
        loop {
            let Some(id) = dst.ids().next() else {
                break;
            };
            let _ = dst.remove(id);
        }
        let mut pool = FD_TABLE_POOL.lock();
        if pool.len() < FD_TABLE_POOL_MAX {
            pool.push(files);
        }
    }
}

#[extern_trait]
impl TaskExt for Box<Thread> {
    fn on_enter(&self) {
        self.time.resume();
        let scope = self.proc_data.scope.read();
        unsafe { ActiveScope::set(&scope) };
        core::mem::forget(scope);
    }

    fn on_leave(&self) {
        self.time.pause();
        ActiveScope::set_global();
        unsafe { self.proc_data.scope.force_read_decrement() };
    }
}

/// Helper trait to access the thread from a task.
pub trait AsThread {
    /// Try to get the thread from the task.
    fn try_as_thread(&self) -> Option<&Thread>;

    /// Get the thread from the task, panicking if it is a kernel task.
    fn as_thread(&self) -> &Thread {
        self.try_as_thread().expect("kernel task")
    }
}

impl AsThread for TaskInner {
    fn try_as_thread(&self) -> Option<&Thread> {
        self.task_ext()
            .map(|ext| ext.downcast_ref::<Box<Thread>>().as_ref())
    }
}

/// [`Process`]-shared data.
pub struct ProcessData {
    pub(crate) cpu: posix::ProcessTime,
    pub(crate) started: core::time::Duration,
    /// The process.
    pub proc: Arc<Process>,
    /// The executable path
    pub exe_path: RwLock<String>,
    /// The command line arguments
    pub cmdline: RwLock<Arc<Vec<String>>>,
    did_exec: AtomicBool,
    /// The virtual memory address space.
    // TODO: scopify
    pub aspace: Arc<Mutex<AddrSpace>>,
    /// The resource scope
    pub scope: RwLock<Scope>,
    /// The user heap top
    heap_top: AtomicUsize,

    /// The resource limits
    pub rlim: RwLock<Rlimits>,

    /// The child exit wait event
    pub child_exit_event: Arc<PollSet>,
    /// Pending child stop/continue status for waitid.
    wait_status: AtomicU32,
    /// Whether the process is stopped by a job-control signal.
    stopped: AtomicBool,
    /// Wakes threads stopped while handling a job-control signal.
    resume_event: Arc<PollSet>,
    /// Self exit event
    pub exit_event: Arc<PollSet>,
    /// The exit signal of the thread
    pub exit_signal: Option<Signo>,

    /// The process signal manager
    pub signal: Arc<ProcessSignalManager>,

    /// The futex table.
    futex_table: Arc<FutexTable>,

    /// The default mask for file permissions.
    umask: AtomicU32,
    credentials: SpinNoIrq<CredentialIds>,
    supplementary_groups: SpinNoIrq<Vec<u32>>,
    capabilities: SpinNoIrq<CapabilitySets>,
}

#[derive(Clone, Copy, Debug)]
pub struct CredentialIds {
    pub real_uid: u32,
    pub effective_uid: u32,
    pub saved_uid: u32,
    pub fsuid: u32,
    pub real_gid: u32,
    pub effective_gid: u32,
    pub saved_gid: u32,
    pub fsgid: u32,
}

impl CredentialIds {
    pub(crate) const ROOT: Self = Self {
        real_uid: 0,
        effective_uid: 0,
        saved_uid: 0,
        fsuid: 0,
        real_gid: 0,
        effective_gid: 0,
        saved_gid: 0,
        fsgid: 0,
    };
}

/// Stores effective, permitted, and inheritable Linux capability masks.
#[derive(Clone, Copy, Debug)]
pub struct CapabilitySets {
    /// Effective capabilities, in low-word then high-word order.
    pub effective: [u32; 2],
    /// Permitted capabilities, in low-word then high-word order.
    pub permitted: [u32; 2],
    /// Inheritable capabilities, in low-word then high-word order.
    pub inheritable: [u32; 2],
}

impl CapabilitySets {
    const ROOT: Self = Self {
        effective: [u32::MAX; 2],
        permitted: [u32::MAX; 2],
        inheritable: [u32::MAX; 2],
    };
}

impl ProcessData {
    /// Create a new [`ProcessData`].
    pub fn new(
        proc: Arc<Process>,
        exe_path: String,
        cmdline: Arc<Vec<String>>,
        aspace: Arc<Mutex<AddrSpace>>,
        signal_actions: Arc<SpinNoIrq<SignalActions>>,
        exit_signal: Option<Signo>,
    ) -> Arc<Self> {
        Arc::new(Self {
            proc,
            cpu: Default::default(),
            started: axhal::time::monotonic_time(),
            exe_path: RwLock::new(exe_path),
            cmdline: RwLock::new(cmdline),
            did_exec: AtomicBool::new(false),
            aspace,
            scope: RwLock::new(Scope::new()),
            heap_top: AtomicUsize::new(crate::config::USER_HEAP_BASE),

            rlim: RwLock::default(),

            child_exit_event: Arc::default(),
            wait_status: AtomicU32::new(0),
            stopped: AtomicBool::new(false),
            resume_event: Arc::default(),
            exit_event: Arc::default(),
            exit_signal,

            signal: Arc::new(ProcessSignalManager::new(
                signal_actions,
                crate::config::SIGNAL_TRAMPOLINE,
            )),

            futex_table: Arc::new(FutexTable::new()),

            umask: AtomicU32::new(0o022),
            credentials: SpinNoIrq::new(CredentialIds::ROOT),
            supplementary_groups: SpinNoIrq::new(alloc::vec![0]),
            capabilities: SpinNoIrq::new(CapabilitySets::ROOT),
        })
    }

    pub(crate) fn did_exec(&self) -> bool {
        self.did_exec.load(Ordering::Acquire)
    }

    pub(crate) fn mark_exec(&self) {
        self.did_exec.store(true, Ordering::Release);
    }

    pub fn credentials(&self) -> CredentialIds {
        *self.credentials.lock()
    }

    pub fn set_credentials(&self, credentials: CredentialIds) {
        *self.credentials.lock() = credentials;
    }

    pub fn supplementary_groups(&self) -> Vec<u32> {
        self.supplementary_groups.lock().clone()
    }

    pub fn set_supplementary_groups(&self, groups: Vec<u32>) {
        *self.supplementary_groups.lock() = groups;
    }

    /// Returns a snapshot of this process's capability sets.
    pub fn capabilities(&self) -> CapabilitySets {
        *self.capabilities.lock()
    }

    /// Replaces this process's capability sets.
    pub fn set_capabilities(&self, capabilities: CapabilitySets) {
        *self.capabilities.lock() = capabilities;
    }

    pub fn set_uid_ids(
        &self,
        real_uid: Option<u32>,
        effective_uid: Option<u32>,
        saved_uid: Option<u32>,
    ) {
        let mut credentials = self.credentials.lock();
        if let Some(uid) = real_uid {
            credentials.real_uid = uid;
        }
        if let Some(uid) = effective_uid {
            credentials.effective_uid = uid;
        }
        if let Some(uid) = saved_uid {
            credentials.saved_uid = uid;
        }
    }

    pub fn set_gid_ids(
        &self,
        real_gid: Option<u32>,
        effective_gid: Option<u32>,
        saved_gid: Option<u32>,
    ) {
        let mut credentials = self.credentials.lock();
        if let Some(gid) = real_gid {
            credentials.real_gid = gid;
        }
        if let Some(gid) = effective_gid {
            credentials.effective_gid = gid;
        }
        if let Some(gid) = saved_gid {
            credentials.saved_gid = gid;
        }
    }

    /// Get the top address of the user heap.
    pub fn get_heap_top(&self) -> usize {
        self.heap_top.load(Ordering::Acquire)
    }

    /// Set the top address of the user heap.
    pub fn set_heap_top(&self, top: usize) {
        self.heap_top.store(top, Ordering::Release)
    }

    /// Linux manual: A "clone" child is one which delivers no signal, or a
    /// signal other than SIGCHLD to its parent upon termination.
    pub fn is_clone_child(&self) -> bool {
        self.exit_signal != Some(Signo::SIGCHLD)
    }

    /// Get the umask.
    pub fn umask(&self) -> u32 {
        self.umask.load(Ordering::SeqCst)
    }

    /// Set the umask.
    pub fn set_umask(&self, umask: u32) {
        self.umask.store(umask, Ordering::SeqCst);
    }

    /// Records a child stop or continue event. The high bits store the event
    /// kind (1 = stopped, 2 = continued) and the low byte stores the signal.
    pub fn set_wait_status(&self, kind: u32, signal: Signo) {
        self.wait_status
            .store((kind << 8) | signal as u32, Ordering::Release);
    }

    /// Returns a pending child stop/continue status, if any.
    pub fn wait_status(&self) -> u32 {
        self.wait_status.load(Ordering::Acquire)
    }

    /// Consumes a child stop/continue status if it has not changed.
    pub fn consume_wait_status(&self, status: u32) {
        let _ = self
            .wait_status
            .compare_exchange(status, 0, Ordering::AcqRel, Ordering::Acquire);
    }

    /// Marks the process stopped and wakes its parent so waitid can report it.
    pub fn stop(&self, signal: Signo) {
        self.stopped.store(true, Ordering::Release);
        self.set_wait_status(1, signal);
        if let Some(parent) = self.proc.parent()
            && let Ok(parent_data) = crate::task::get_process_data(parent.pid())
        {
            parent_data.child_exit_event.wake();
        }
    }

    /// Resumes a stopped process and reports the transition to waitid.
    pub fn continue_process(&self) {
        if self.stopped.swap(false, Ordering::AcqRel) {
            self.set_wait_status(2, Signo::SIGCONT);
            self.resume_event.wake();
            if let Some(parent) = self.proc.parent()
                && let Ok(parent_data) = crate::task::get_process_data(parent.pid())
            {
                parent_data.child_exit_event.wake();
            }
        }
    }

    /// Whether the process is currently stopped.
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }

    /// Waits until a SIGCONT resumes the process.
    pub fn wait_until_resumed(&self) {
        let mut guard = axpoll::PollSetGuard::new(&self.resume_event);
        let _ =
            axtask::future::block_on(axtask::future::interruptible(core::future::poll_fn(|cx| {
                if !self.is_stopped() {
                    return core::task::Poll::Ready(());
                }
                self.resume_event.register(cx.waker());
                guard.arm(cx.waker());
                if !self.is_stopped() {
                    core::task::Poll::Ready(())
                } else {
                    core::task::Poll::Pending
                }
            })));
    }

    /// Set the umask and return the old value.
    pub fn replace_umask(&self, umask: u32) -> u32 {
        self.umask.swap(umask, Ordering::SeqCst)
    }
}
