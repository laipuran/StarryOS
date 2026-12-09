use core::sync::atomic::{AtomicU32, Ordering};

// Linux's TAINT_WARN bit. Ordinary warnings about requests or unsupported
// devices do not indicate a kernel invariant failure and must not set it.
const WARN: u32 = 1 << 9;
static TAINT: AtomicU32 = AtomicU32::new(0);

pub(crate) fn mark_warning() {
    TAINT.fetch_or(WARN, Ordering::Relaxed);
}

pub(crate) fn flags() -> u32 {
    TAINT.load(Ordering::Relaxed)
}
