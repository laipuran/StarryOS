// Modified by Team 又是内核 (2026) from axfs-ng-vfs 0.1.1 (crates.io).
use alloc::sync::Arc;
use core::ops::Deref;
use core::sync::atomic::{AtomicU64, Ordering};

use axpoll::Pollable;

use super::NodeOps;
use crate::{VfsError, VfsResult};

/// Shared cached logical length and its lifecycle flags for one inode.
///
/// The value is a hint owned by the VFS layer and shared with the high-level
/// page cache so hot reads/writes avoid a filesystem trait call.
pub struct FileLengthCache {
    state: AtomicU64,
}

impl FileLengthCache {
    const INVALID: u64 = 1 << 63;
    const RETIRED: u64 = 1 << 62;
    const UNKNOWN: u64 = Self::RETIRED - 1;
    pub const MAX_LEN: u64 = Self::UNKNOWN - 1;

    pub fn new() -> Self {
        Self {
            state: AtomicU64::new(Self::UNKNOWN),
        }
    }

    #[inline(always)]
    pub fn cached_len(&self) -> Option<u64> {
        let state = self.state.load(Ordering::Relaxed);
        if state & Self::INVALID != 0 {
            return None;
        }
        let len = state & Self::UNKNOWN;
        (len != Self::UNKNOWN).then_some(len)
    }

    #[inline(always)]
    pub fn is_valid(&self) -> bool {
        self.state.load(Ordering::Relaxed) & Self::INVALID == 0
    }

    #[inline(always)]
    pub fn set_len(&self, len: u64) {
        if len > Self::MAX_LEN {
            return;
        }
        let mut state = self.state.load(Ordering::Relaxed);
        loop {
            if state & Self::INVALID != 0 {
                return;
            }
            let new = (state & !Self::UNKNOWN) | len;
            match self
                .state
                .compare_exchange_weak(state, new, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return,
                Err(current) => state = current,
            }
        }
    }

    /// Advises a deferred length extension. Returns `false` if the cache is
    /// invalid, retired, or no longer holds `expected_old`.
    #[inline(always)]
    pub fn extend_deferred(&self, expected_old: u64, new: u64) -> bool {
        if new > Self::MAX_LEN {
            return false;
        }
        let mut state = self.state.load(Ordering::Relaxed);
        loop {
            if state & (Self::INVALID | Self::RETIRED) != 0
                || (state & Self::UNKNOWN) != expected_old
            {
                return false;
            }
            let new_state = (state & !Self::UNKNOWN) | new;
            match self.state.compare_exchange_weak(
                state,
                new_state,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(current) => state = current,
            }
        }
    }

    pub fn clear_len(&self) {
        let mut state = self.state.load(Ordering::Relaxed);
        loop {
            if state & Self::UNKNOWN == Self::UNKNOWN {
                return;
            }
            let new = (state & !Self::UNKNOWN) | Self::UNKNOWN;
            match self
                .state
                .compare_exchange_weak(state, new, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return,
                Err(current) => state = current,
            }
        }
    }

    pub fn has_retired(&self) -> bool {
        self.state.load(Ordering::Relaxed) & Self::RETIRED != 0
    }

    pub fn mark_retired(&self) {
        self.state.fetch_or(Self::RETIRED, Ordering::Relaxed);
    }

    pub fn invalidate(&self) {
        self.state.fetch_or(Self::INVALID, Ordering::Relaxed);
    }
}

impl Default for FileLengthCache {
    fn default() -> Self {
        Self::new()
    }
}

pub trait FileNodeOps: NodeOps + Pollable {
    /// Reads a number of bytes starting from a given offset.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> VfsResult<usize>;

    /// Writes a number of bytes starting from a given offset.
    fn write_at(&self, buf: &[u8], offset: u64) -> VfsResult<usize>;

    /// Appends data to the file.
    ///
    /// Returns `(written, offset)` where `written` is the number of bytes
    /// written and `offset` is the new file size.
    fn append(&self, buf: &[u8]) -> VfsResult<(usize, u64)>;

    /// Sets the size of the file.
    fn set_len(&self, len: u64) -> VfsResult<()>;

    /// Extends the logical file size without necessarily materializing it on disk.
    ///
    /// Filesystems that cannot defer length extension keep the default behavior.
    fn set_len_deferred(&self, len: u64) -> VfsResult<()> {
        self.set_len(len)
    }

    /// Returns the shared logical-length hint for this file, when available.
    fn length_cache(&self) -> Option<Arc<FileLengthCache>> {
        None
    }

    /// Called if a deferred extension was racing with inode-generation reuse.
    fn notify_retired_len_update(&self) {}

    /// Returns whether deferred length extension can leave the on-disk size behind.
    fn supports_deferred_len(&self) -> bool {
        false
    }

    /// Sets the file's symlink target.
    fn set_symlink(&self, target: &str) -> VfsResult<()>;

    /// Manipulates the underlying device parameters of special files.
    fn ioctl(&self, _cmd: u32, _arg: usize) -> VfsResult<usize> {
        Err(VfsError::NotATty)
    }
}

#[repr(transparent)]
pub struct FileNode(Arc<dyn FileNodeOps>);

impl Deref for FileNode {
    type Target = dyn FileNodeOps;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl From<FileNode> for Arc<dyn NodeOps> {
    fn from(node: FileNode) -> Self {
        node.0.clone()
    }
}

impl FileNode {
    pub fn new(ops: Arc<dyn FileNodeOps>) -> Self {
        Self(ops)
    }

    pub fn inner(&self) -> &Arc<dyn FileNodeOps> {
        &self.0
    }

    pub fn downcast<T: FileNodeOps>(self: &Arc<Self>) -> VfsResult<Arc<T>> {
        self.0
            .clone()
            .into_any()
            .downcast()
            .map_err(|_| VfsError::InvalidInput)
    }
}
