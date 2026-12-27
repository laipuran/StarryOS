// Modified by Team 又是内核 (2026) from axfs-ng-vfs 0.1.1 (crates.io).
use alloc::sync::Arc;
use core::sync::atomic::{AtomicU64, Ordering};

use inherit_methods_macro::inherit_methods;

use crate::{DirEntry, VfsError, VfsResult};

/// A reservation follows the cached page, including allocation failure and eviction.
#[derive(Debug)]
pub struct PageCharge(Arc<AtomicU64>);

impl PageCharge {
    pub fn reserve(free: &Arc<AtomicU64>) -> VfsResult<Self> {
        free.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
            .map_err(|_| VfsError::StorageFull)?;
        Ok(Self(free.clone()))
    }
}

impl Drop for PageCharge {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

pub struct StatFs {
    pub fs_type: u32,
    pub block_size: u32,
    pub blocks: u64,
    pub blocks_free: u64,
    pub blocks_available: u64,

    pub file_count: u64,
    pub free_file_count: u64,

    pub name_length: u32,
    pub fragment_size: u32,
    pub mount_flags: u32,
}

/// Trait for filesystem operations
pub trait FilesystemOps: Send + Sync {
    /// Reserves backing storage for a new in-memory file page.
    fn reserve_page(&self) -> VfsResult<Option<PageCharge>> {
        Ok(None)
    }

    /// Gets the name of the filesystem
    fn name(&self) -> &str;

    /// Gets the root directory entry of the filesystem
    fn root_dir(&self) -> DirEntry;

    /// Returns statistics about the filesystem
    fn stat(&self) -> VfsResult<StatFs>;

    /// Flushes the filesystem, ensuring all data is written to disk
    fn flush(&self) -> VfsResult<()> {
        Ok(())
    }
}

#[derive(Clone)]
pub struct Filesystem {
    ops: Arc<dyn FilesystemOps>,
}

#[inherit_methods(from = "self.ops")]
impl Filesystem {
    pub fn name(&self) -> &str;

    pub fn root_dir(&self) -> DirEntry;

    pub fn stat(&self) -> VfsResult<StatFs>;
}

impl Filesystem {
    pub fn new(ops: Arc<dyn FilesystemOps>) -> Self {
        Self { ops }
    }
}
