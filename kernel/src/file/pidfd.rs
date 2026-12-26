// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{
    borrow::Cow,
    sync::{Arc, Weak},
};
use core::{
    sync::atomic::{AtomicBool, Ordering},
    task::Context,
};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, PollSet, Pollable};
use axtask::AxTaskRef;
use starry_process::Pid;

use crate::{
    file::FileLike,
    task::{AsThread, ProcessData, Thread, get_task},
};

pub struct PidFd {
    proc_data: Weak<ProcessData>,
    target_tid: Pid,
    exit_event: Arc<PollSet>,
    thread_exit: Option<Arc<AtomicBool>>,

    non_blocking: AtomicBool,
}
impl PidFd {
    pub fn new_process(proc_data: &Arc<ProcessData>) -> Self {
        Self {
            proc_data: Arc::downgrade(proc_data),
            target_tid: proc_data.proc.pid(),
            exit_event: proc_data.exit_event.clone(),
            thread_exit: None,

            non_blocking: AtomicBool::new(false),
        }
    }

    pub(crate) fn new_thread(tid: Pid, thread: &Thread) -> Self {
        Self {
            proc_data: Arc::downgrade(&thread.proc_data),
            target_tid: tid,
            exit_event: thread.exit_event.clone(),
            thread_exit: Some(thread.exit.clone()),

            non_blocking: AtomicBool::new(false),
        }
    }

    pub fn process_data(&self) -> AxResult<Arc<ProcessData>> {
        // For threads, the pidfd is invalid once the thread exits, even if its
        // process is still alive.
        if let Some(thread_exit) = &self.thread_exit
            && thread_exit.load(Ordering::Acquire)
        {
            return Err(AxError::NoSuchProcess);
        }
        self.proc_data.upgrade().ok_or(AxError::NoSuchProcess)
    }

    pub(crate) fn target_task(&self) -> AxResult<AxTaskRef> {
        let proc_data = self.process_data()?;
        let task = get_task(self.target_tid)?;
        if !Arc::ptr_eq(&task.as_thread().proc_data, &proc_data) {
            return Err(AxError::NoSuchProcess);
        }
        Ok(task)
    }
}
impl FileLike for PidFd {
    fn path(&self) -> Cow<'_, str> {
        "anon_inode:[pidfd]".into()
    }

    fn set_nonblocking(&self, nonblocking: bool) -> AxResult {
        self.non_blocking.store(nonblocking, Ordering::Release);
        Ok(())
    }

    fn nonblocking(&self) -> bool {
        self.non_blocking.load(Ordering::Acquire)
    }
}

impl Pollable for PidFd {
    fn poll(&self) -> IoEvents {
        // Exit marks the process zombie before waking exit_event, while its
        // task may still retain ProcessData until garbage collection.
        let alive = self.proc_data.upgrade().is_some_and(|data| {
            !data.proc.is_zombie()
                && self
                    .thread_exit
                    .as_ref()
                    .is_none_or(|it| !it.load(Ordering::Acquire))
        });
        let mut events = IoEvents::empty();
        events.set(IoEvents::IN, !alive);
        events
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        if events.contains(IoEvents::IN) {
            self.exit_event.register(context.waker());
        }
    }

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents) {
        if events.contains(IoEvents::IN) {
            self.exit_event.unregister(waker);
        }
    }
}
