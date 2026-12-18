use alloc::borrow::Cow;
use core::{
    sync::atomic::{AtomicBool, Ordering},
    task::Context,
};

use axerrno::{AxError, AxResult};
use axpoll::{IoEvents, Pollable};
use bitflags::bitflags;
use linux_raw_sys::general::{
    CLOCK_BOOTTIME, CLOCK_BOOTTIME_ALARM, CLOCK_MONOTONIC, CLOCK_REALTIME, CLOCK_REALTIME_ALARM,
    TFD_CLOEXEC, TFD_NONBLOCK,
};

use super::io::should_fallback_to_qemu;
use crate::file::{FileLike, add_file_like};

bitflags! {
    #[derive(Debug, Clone, Copy, Default)]
    struct TimerFdFlags: u32 {
        const CLOEXEC = TFD_CLOEXEC;
        const NONBLOCK = TFD_NONBLOCK;
    }
}

struct TimerFd {
    _clock_id: i32,
    non_blocking: AtomicBool,
}

impl TimerFd {
    fn new(clock_id: i32, non_blocking: bool) -> Self {
        Self {
            _clock_id: clock_id,
            non_blocking: AtomicBool::new(non_blocking),
        }
    }
}

impl FileLike for TimerFd {
    fn path(&self) -> Cow<'_, str> {
        "anon_inode:[timerfd]".into()
    }

    fn nonblocking(&self) -> bool {
        self.non_blocking.load(Ordering::Acquire)
    }

    fn set_nonblocking(&self, non_blocking: bool) -> AxResult {
        self.non_blocking.store(non_blocking, Ordering::Release);
        Ok(())
    }
}

impl Pollable for TimerFd {
    fn poll(&self) -> IoEvents {
        IoEvents::empty()
    }

    fn register(&self, _context: &mut Context<'_>, _events: IoEvents) {}
}

pub fn sys_timerfd_create(clock_id: i32, flags: u32) -> AxResult<isize> {
    if should_fallback_to_qemu() {
        return Err(AxError::Unsupported);
    }

    if !matches!(
        clock_id as u32,
        CLOCK_REALTIME
            | CLOCK_MONOTONIC
            | CLOCK_BOOTTIME
            | CLOCK_REALTIME_ALARM
            | CLOCK_BOOTTIME_ALARM
    ) {
        return Err(AxError::InvalidInput);
    }

    let flags = TimerFdFlags::from_bits(flags).ok_or(AxError::InvalidInput)?;
    let timer_fd = TimerFd::new(clock_id, flags.contains(TimerFdFlags::NONBLOCK));
    add_file_like(
        alloc::sync::Arc::new(timer_fd),
        flags.contains(TimerFdFlags::CLOEXEC),
    )
    .map(|fd| fd as isize)
}
