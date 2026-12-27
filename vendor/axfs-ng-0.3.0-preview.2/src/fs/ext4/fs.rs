// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
use alloc::{
    collections::BTreeMap,
    sync::{Arc, Weak},
};
use core::{
    cell::OnceCell,
    sync::atomic::{AtomicU64, Ordering},
};

use axdriver::AxBlockDevice;
use axfs_ng_vfs::{
    DirEntry, DirNode, FileLengthCache, Filesystem, FilesystemOps, Metadata, NodeUserData,
    Reference, StatFs, TypeMap, VfsResult, path::MAX_NAME_LEN,
};
use kspin::{SpinNoPreempt as Mutex, SpinNoPreemptGuard as MutexGuard};
use lwext4_rust::{FsConfig, ffi::EXT4_ROOT_INO};

use super::{
    Ext4Disk, Inode,
    util::{LwExt4Filesystem, into_vfs_err},
};

const EXT4_CONFIG: FsConfig = FsConfig { bcache_size: 4096 };

static NEXT_FS_ID: AtomicU64 = AtomicU64::new(1);

/// Stable identity of an ext4 inode for the bounded reopen page cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct InodeCacheKey {
    pub(crate) fs: u64,
    pub(crate) ino: u32,
    pub(crate) generation: u64,
}

/// State shared by every VFS node handle for the same live ext4 inode.
pub(crate) struct InodeCacheState {
    key: InodeCacheKey,
    user_data: NodeUserData,
    version: AtomicU64,
    length: Arc<FileLengthCache>,
    metadata: Mutex<Option<Metadata>>,
}

impl InodeCacheState {
    pub(crate) fn key(&self) -> InodeCacheKey {
        self.key
    }

    pub(crate) fn user_data(&self) -> &NodeUserData {
        &self.user_data
    }

    pub(crate) fn is_valid(&self) -> bool {
        self.length.is_valid()
    }

    pub(crate) fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    pub(crate) fn mark_changed(&self) {
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    pub(crate) fn length_cache(&self) -> Arc<FileLengthCache> {
        self.length.clone()
    }

    #[inline(always)]
    pub(crate) fn cached_len(&self) -> Option<u64> {
        self.length.cached_len()
    }

    #[inline(always)]
    pub(crate) fn set_cached_len(&self, len: u64) {
        self.length.set_len(len);
    }

    #[inline(always)]
    pub(crate) fn update_cached_len_unchecked(&self, len: u64) {
        self.length.set_len(len);
    }

    pub(crate) fn clear_cached_len(&self) {
        self.length.clear_len();
    }

    #[inline(always)]
    pub(crate) fn has_retired_generation(&self) -> bool {
        self.length.has_retired()
    }

    fn mark_retired_generation(&self) {
        self.length.mark_retired();
    }

    pub(crate) fn cached_metadata(&self) -> Option<Metadata> {
        if !self.is_valid() {
            return None;
        }
        let mut metadata = self.metadata.lock().clone()?;
        // A deferred logical extension may not be materialized in the on-disk
        // inode yet; keep cached read-only metadata consistent with the
        // shared logical length hint.
        if let Some(len) = self.length.cached_len() {
            metadata.size = len;
        }
        Some(metadata)
    }

    pub(crate) fn set_cached_metadata(&self, metadata: Metadata) {
        if self.is_valid() {
            *self.metadata.lock() = Some(metadata);
        }
    }

    pub(crate) fn invalidate_metadata(&self) {
        *self.metadata.lock() = None;
    }

    fn invalidate(&self) {
        self.length.invalidate();
        self.invalidate_metadata();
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

const NEGATIVE_NAME_MAX: usize = 64;

#[derive(Clone, Copy)]
struct NegativeLookup {
    len: u8,
    bytes: [u8; NEGATIVE_NAME_MAX],
}

struct NegativeLookupCache {
    entries: BTreeMap<u32, NegativeLookup>,
}

pub struct Ext4Filesystem {
    id: u64,
    inner: Mutex<LwExt4Filesystem>,
    root_dir: OnceCell<DirEntry>,
    inode_cache: Mutex<InodeCacheTable>,
    dir_negative: Mutex<NegativeLookupCache>,
}

impl Ext4Filesystem {
    pub fn new(dev: AxBlockDevice) -> VfsResult<Filesystem> {
        let ext4 =
            lwext4_rust::Ext4Filesystem::new(Ext4Disk(dev), EXT4_CONFIG).map_err(into_vfs_err)?;

        let fs = Arc::new(Self {
            id: NEXT_FS_ID.fetch_add(1, Ordering::Relaxed),
            inner: Mutex::new(ext4),
            root_dir: OnceCell::new(),
            inode_cache: Mutex::new(InodeCacheTable {
                next_generation: 1,
                entries: BTreeMap::new(),
            }),
            dir_negative: Mutex::new(NegativeLookupCache {
                entries: BTreeMap::new(),
            }),
        });
        let _ = fs.root_dir.set(DirEntry::new_dir(
            |this| DirNode::new(Inode::new(fs.clone(), EXT4_ROOT_INO, Some(this), false)),
            Reference::root(),
        ));
        Ok(Filesystem::new(fs))
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, LwExt4Filesystem> {
        self.inner.lock()
    }

    pub(crate) fn has_negative_lookup(&self, parent: u32, name: &str) -> bool {
        if name.len() > NEGATIVE_NAME_MAX {
            return false;
        }
        let cache = self.dir_negative.lock();
        cache.entries.get(&parent).is_some_and(|entry| {
            entry.len as usize == name.len()
                && &entry.bytes[..name.len()] == name.as_bytes()
        })
    }

    pub(crate) fn remember_negative_lookup(&self, parent: u32, name: &str) {
        if name.len() > NEGATIVE_NAME_MAX {
            return;
        }
        let mut bytes = [0u8; NEGATIVE_NAME_MAX];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        self.dir_negative.lock().entries.insert(
            parent,
            NegativeLookup {
                len: name.len() as u8,
                bytes,
            },
        );
    }

    pub(crate) fn invalidate_negative_lookup(&self, parent: u32) {
        self.dir_negative.lock().entries.remove(&parent);
    }

    /// Installs a fresh inode cache state for a newly created inode while
    /// retiring any prior state and negative lookup entries for it.
    pub(crate) fn create_inode_cache_state(
        &self,
        parent: u32,
        ino: u32,
        metadata: Metadata,
        cached_len: Option<u64>,
    ) -> Arc<InodeCacheState> {
        let old_key = {
            {
                let mut negative = self.dir_negative.lock();
                negative.entries.remove(&parent);
                if ino != parent {
                    negative.entries.remove(&ino);
                }
            }
            let mut table = self.inode_cache.lock();
            let old_key = table.entries.remove(&ino).map(|slot| {
                if let Some(state) = slot.state.upgrade() {
                    state.invalidate();
                    state.mark_retired_generation();
                }
                InodeCacheKey {
                    fs: self.id,
                    ino,
                    generation: slot.generation,
                }
            });
            let generation = table.next_generation;
            table.next_generation += 1;
            let length = Arc::new(FileLengthCache::new());
            if let Some(len) = cached_len {
                length.set_len(len);
            }
            let state = Arc::new(InodeCacheState {
                key: InodeCacheKey {
                    fs: self.id,
                    ino,
                    generation,
                },
                user_data: NodeUserData::new(TypeMap::new()),
                version: AtomicU64::new(0),
                length,
                metadata: Mutex::new(Some(metadata)),
            });
            table.entries.insert(
                ino,
                InodeCacheSlot {
                    generation,
                    state: Arc::downgrade(&state),
                },
            );
            (state, old_key)
        };
        let (state, old_key) = old_key;
        if let Some(key) = old_key {
            crate::highlevel::invalidate_reopen_cache_key(key);
        }
        state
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
            version: AtomicU64::new(0),
            length: Arc::new(FileLengthCache::new()),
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

    /// Clears cached metadata for a live inode state, when still present.
    pub(crate) fn invalidate_metadata_for_inode(&self, ino: u32) {
        let state = {
            let table = self.inode_cache.lock();
            table
                .entries
                .get(&ino)
                .and_then(|slot| slot.state.upgrade())
        };
        if let Some(state) = state {
            state.invalidate_metadata();
        }
    }

    /// Clears the cached length of another live generation for the same inode number.
    pub(crate) fn invalidate_other_inode_length(
        &self,
        ino: u32,
        source: &Arc<InodeCacheState>,
    ) {
        let state = {
            let table = self.inode_cache.lock();
            table
                .entries
                .get(&ino)
                .and_then(|slot| slot.state.upgrade())
        };
        if let Some(state) = state
            && !Arc::ptr_eq(&state, source)
        {
            state.clear_cached_len();
            state.invalidate_metadata();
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

    /// Invalidates directory caches after unlinking `child` from `parent`.
    pub(crate) fn finish_unlink(&self, parent: u32, child: u32, is_dir: bool, nlink: u16) {
        let retire = is_dir || nlink <= 1;
        {
            let mut negative = self.dir_negative.lock();
            negative.entries.remove(&parent);
            if retire {
                negative.entries.remove(&child);
            }
        }
        if retire {
            self.reset_inode_cache_locked_removed(child);
        } else {
            self.invalidate_inode_cache(child);
            self.invalidate_metadata_for_inode(child);
        }
    }

    fn reset_inode_cache_locked_removed(&self, ino: u32) {
        let key = {
            let mut table = self.inode_cache.lock();
            table.entries.remove(&ino).map(|slot| {
                if let Some(state) = slot.state.upgrade() {
                    state.invalidate();
                    state.mark_retired_generation();
                }
                InodeCacheKey {
                    fs: self.id,
                    ino,
                    generation: slot.generation,
                }
            })
        };
        if let Some(key) = key {
            crate::highlevel::invalidate_reopen_cache_key(key);
        }
    }

    /// Retires an inode identity before the ext4 inode number can be reused.
    pub(crate) fn reset_inode_cache(&self, ino: u32) {
        self.dir_negative.lock().entries.remove(&ino);
        let key = {
            let mut table = self.inode_cache.lock();
            table.entries.remove(&ino).map(|slot| {
                if let Some(state) = slot.state.upgrade() {
                    state.invalidate();
                    // Mark before releasing the table lock so a live old handle
                    // cannot miss the marker while a new generation is created.
                    state.mark_retired_generation();
                }
                InodeCacheKey {
                    fs: self.id,
                    ino,
                    generation: slot.generation,
                }
            })
        };
        if let Some(key) = key {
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
