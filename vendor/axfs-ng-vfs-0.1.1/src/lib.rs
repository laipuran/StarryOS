// Modified by Team 又是内核 (2026) from axfs-ng-vfs 0.1.1 (crates.io).
#![no_std]

extern crate alloc;

mod fs;
mod mount;
mod node;
pub mod path;
mod types;

pub use fs::*;
pub use mount::*;
pub use node::*;
pub use types::*;

pub type VfsError = axerrno::AxError;
pub type VfsResult<T> = Result<T, VfsError>;

use core::sync::atomic::{AtomicU64, Ordering};

static NAMESPACE_GENERATION: AtomicU64 = AtomicU64::new(0);

/// Returns a generation that advances whenever paths or mounts can change.
pub fn namespace_generation() -> u64 {
    NAMESPACE_GENERATION.load(Ordering::Acquire)
}

/// Marks namespace path/mount topology as changed.
pub fn bump_namespace_generation() {
    NAMESPACE_GENERATION.fetch_add(1, Ordering::AcqRel);
}

use spin::{Mutex, MutexGuard};
