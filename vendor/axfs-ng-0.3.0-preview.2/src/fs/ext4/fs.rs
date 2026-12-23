use alloc::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};
use core::{
    cell::OnceCell,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

use axdriver::AxBlockDevice;
use axfs_ng_vfs::{
    DirEntry, DirNode, Filesystem, FilesystemOps, Metadata, NodeUserData, Reference, StatFs,
    TypeMap, VfsResult, path::MAX_NAME_LEN,
};
use kspin::{SpinNoPreempt as Mutex, SpinNoPreemptGuard as MutexGuard};
use lwext4_rust::{FsConfig, ffi::EXT4_ROOT_INO};

use super::{
    Ext4Disk, Inode,
    util::{LwExt4Filesystem, into_vfs_err},
};

const EXT4_CONFIG: FsConfig = FsConfig { bcache_size: 256 };

static NEXT_FS_ID: AtomicU64 = AtomicU64::new(1);
const UNKNOWN_LENGTH: u64 = u64::MAX;

/// Stable identity of an ext4 inode for the bounded reopen page cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct InodeCacheKey {
    pub(crate) fs: u64,
    pub(crate) ino: u32,
    pub(crate) generation: u64,
}

struct CachedMetadata {
    epoch: u64,
    metadata: Metadata,
}

/// State shared by every VFS node handle for the same live ext4 inode.
pub(crate) struct InodeCacheState {
    key: InodeCacheKey,
    user_data: NodeUserData,
    invalidated: AtomicBool,
    version: AtomicU64,
    length: AtomicU64,
    metadata: Mutex<Option<CachedMetadata>>,
}

impl InodeCacheState {
    pub(crate) fn key(&self) -> InodeCacheKey {
        self.key
    }

    pub(crate) fn user_data(&self) -> &NodeUserData {
        &self.user_data
    }

    pub(crate) fn is_valid(&self) -> bool {
        !self.invalidated.load(Ordering::Acquire)
    }

    pub(crate) fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    pub(crate) fn mark_changed(&self) {
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    pub(crate) fn cached_len(&self) -> Option<u64> {
        if !self.is_valid() {
            return None;
        }
        let len = self.length.load(Ordering::Acquire);
        (len != UNKNOWN_LENGTH).then_some(len)
    }

    pub(crate) fn set_cached_len(&self, len: u64) {
        if !self.is_valid() {
            return;
        }
        self.length.store(len, Ordering::Release);
    }

    pub(crate) fn clear_cached_len(&self) {
        self.length.store(UNKNOWN_LENGTH, Ordering::Release);
    }

    pub(crate) fn cached_metadata(&self, epoch: u64) -> Option<Metadata> {
        if !self.is_valid() {
            return None;
        }
        let guard = self.metadata.lock();
        let cached = guard.as_ref()?;
        (cached.epoch == epoch).then(|| cached.metadata.clone())
    }

    pub(crate) fn set_cached_metadata(&self, epoch: u64, metadata: Metadata) {
        if !self.is_valid() {
            return;
        }
        *self.metadata.lock() = Some(CachedMetadata { epoch, metadata });
    }

    pub(crate) fn clear_cached_metadata(&self) {
        *self.metadata.lock() = None;
    }

    fn invalidate(&self) {
        self.invalidated.store(true, Ordering::Release);
        self.clear_cached_len();
        self.clear_cached_metadata();
        self.mark_changed();
    }
}

struct InodeCacheSlot {
    generation: u64,
    state: Weak<InodeCacheState>,
}

struct InodeCacheTable {
    next_generation: u64,
    entries: BTreeMap<u32, InodeCacheSlot>,
}

pub struct Ext4Filesystem {
    id: u64,
    inner: Mutex<LwExt4Filesystem>,
    metadata_epoch: AtomicU64,
    root_dir: OnceCell<DirEntry>,
    inode_cache: Mutex<InodeCacheTable>,
}

impl Ext4Filesystem {
    pub fn new(dev: AxBlockDevice) -> VfsResult<Filesystem> {
        let ext4 =
            lwext4_rust::Ext4Filesystem::new(Ext4Disk(dev), EXT4_CONFIG).map_err(into_vfs_err)?;

        let fs = Arc::new(Self {
            id: NEXT_FS_ID.fetch_add(1, Ordering::Relaxed),
            inner: Mutex::new(ext4),
            metadata_epoch: AtomicU64::new(0),
            root_dir: OnceCell::new(),
            inode_cache: Mutex::new(InodeCacheTable {
                next_generation: 1,
                entries: BTreeMap::new(),
            }),
        });
        let _ = fs.root_dir.set(DirEntry::new_dir(
            |this| DirNode::new(Inode::new(fs.clone(), EXT4_ROOT_INO, Some(this), false)),
            Reference::root(),
        ));
        Ok(Filesystem::new(fs))
    }

    /// Acquires the filesystem lock and advances the metadata epoch.
    ///
    /// Every lock acquisition may observe or change ext4 metadata, so
    /// cached metadata from an older epoch must not be reused.
    pub(crate) fn lock(&self) -> MutexGuard<'_, LwExt4Filesystem> {
        let guard = self.inner.lock();
        self.metadata_epoch.fetch_add(1, Ordering::SeqCst);
        guard
    }

    pub(crate) fn metadata_epoch(&self) -> u64 {
        self.metadata_epoch.load(Ordering::SeqCst)
    }

    pub(crate) fn inode_cache_state(&self, ino: u32) -> Arc<InodeCacheState> {
        let mut table = self.inode_cache.lock();
        let generation = if let Some(slot) = table.entries.get(&ino) {
            if let Some(state) = slot.state.upgrade() {
                return state;
            }
            slot.generation
        } else {
            let generation = table.next_generation;
            table.next_generation += 1;
            generation
        };
        let state = Arc::new(InodeCacheState {
            key: InodeCacheKey {
                fs: self.id,
                ino,
                generation,
            },
            user_data: NodeUserData::new(TypeMap::new()),
            invalidated: AtomicBool::new(false),
            version: AtomicU64::new(0),
            length: AtomicU64::new(UNKNOWN_LENGTH),
            metadata: Mutex::new(None),
        });
        table.entries.insert(
            ino,
            InodeCacheSlot {
                generation,
                state: Arc::downgrade(&state),
            },
        );
        state
    }

    /// Clears the cached length of another live generation for the same inode number.
    pub(crate) fn invalidate_other_inode_length(
        &self,
        ino: u32,
        source: &Arc<InodeCacheState>,
    ) {
        let table = self.inode_cache.lock();
        if let Some(slot) = table.entries.get(&ino)
            && let Some(state) = slot.state.upgrade()
            && !Arc::ptr_eq(&state, source)
        {
            state.clear_cached_len();
            state.clear_cached_metadata();
        }
    }

    /// Drops cached pages for an inode that may still have other hard links.
    pub(crate) fn invalidate_inode_cache(&self, ino: u32) {
        let key = {
            let table = self.inode_cache.lock();
            table.entries.get(&ino).map(|slot| InodeCacheKey {
                fs: self.id,
                ino,
                generation: slot.generation,
            })
        };
        if let Some(key) = key {
            crate::highlevel::invalidate_reopen_cache_key(key);
        }
    }

    /// Retires an inode identity before the ext4 inode number can be reused.
    pub(crate) fn reset_inode_cache(&self, ino: u32) {
        let old = {
            let mut table = self.inode_cache.lock();
            table.entries.remove(&ino).map(|slot| {
                let state = slot.state.upgrade();
                (
                    InodeCacheKey {
                        fs: self.id,
                        ino,
                        generation: slot.generation,
                    },
                    state,
                )
            })
        };
        if let Some((key, state)) = old {
            if let Some(state) = state {
                state.invalidate();
            }
            crate::highlevel::invalidate_reopen_cache_key(key);
        }
    }
}

unsafe impl Send for Ext4Filesystem {}

unsafe impl Sync for Ext4Filesystem {}

impl FilesystemOps for Ext4Filesystem {
    fn name(&self) -> &str {
        "ext4"
    }

    fn root_dir(&self) -> DirEntry {
        self.root_dir.get().unwrap().clone()
    }

    fn stat(&self) -> VfsResult<StatFs> {
        let mut fs = self.lock();
        let stat = fs.stat().map_err(into_vfs_err)?;
        Ok(StatFs {
            fs_type: 0xef53,
            block_size: stat.block_size as _,
            blocks: stat.blocks_count,
            blocks_free: stat.free_blocks_count,
            blocks_available: stat.free_blocks_count,

            file_count: stat.inodes_count as _,
            free_file_count: stat.free_inodes_count as _,

            name_length: MAX_NAME_LEN as _,
            fragment_size: 0,
            mount_flags: 0,
        })
    }

    fn flush(&self) -> VfsResult<()> {
        self.inner.lock().flush().map_err(into_vfs_err)
    }
}
