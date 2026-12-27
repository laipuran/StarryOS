// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
use alloc::sync::Arc;
use core::marker::PhantomPinned;

use axdriver::{AxBlockDevice, prelude::BlockDriverOps};
use axfs_ng_vfs::{
    DirEntry, Filesystem, FilesystemOps, Reference, StatFs, VfsError, VfsResult, path::MAX_NAME_LEN,
};
use axsync::Mutex as BlockDeviceMutex;
use kspin::{SpinNoPreempt as Mutex, SpinNoPreemptGuard as MutexGuard};
use slab::Slab;

use super::{dir::FatDirNode, disk::SeekableDisk, ff, util::into_vfs_err};

pub struct FatFilesystemInner {
    pub inner: ff::FileSystem,
    inode_allocator: Slab<()>,
    _pinned: PhantomPinned,
}

impl FatFilesystemInner {
    pub(crate) fn alloc_inode(&mut self) -> u64 {
        self.inode_allocator.insert(()) as u64 + 1
    }

    pub(crate) fn release_inode(&mut self, ino: u64) {
        self.inode_allocator.remove(ino as usize - 1);
    }
}

pub struct FatFilesystem {
    inner: Mutex<FatFilesystemInner>,
    root_dir: Mutex<Option<DirEntry>>,
}

impl FatFilesystem {
    #[cfg(not(feature = "ext4"))]
    pub fn new(dev: AxBlockDevice) -> VfsResult<Filesystem> {
        Self::new_with_disk(SeekableDisk::new(dev))
    }

    pub fn new_partition(
        dev: Arc<BlockDeviceMutex<AxBlockDevice>>,
        start_block: u64,
        num_blocks: u64,
    ) -> VfsResult<Filesystem> {
        let device = dev.lock();
        if !device.block_size().is_power_of_two()
            || start_block > device.num_blocks()
            || num_blocks > device.num_blocks() - start_block
        {
            return Err(VfsError::InvalidInput);
        }
        drop(device);

        Self::new_with_disk(SeekableDisk::new_partition(dev, start_block, num_blocks))
    }

    fn new_with_disk(disk: SeekableDisk) -> VfsResult<Filesystem> {
        let mut inner = FatFilesystemInner {
            inner: ff::FileSystem::new(disk, fatfs::FsOptions::new()).map_err(into_vfs_err)?,
            inode_allocator: Slab::new(),
            _pinned: PhantomPinned,
        };
        let root_inode = inner.alloc_inode();
        let result = Arc::new(Self {
            inner: Mutex::new(inner),
            root_dir: Mutex::default(),
        });

        let root_dir = DirEntry::new_dir(
            |this| {
                FatDirNode::new(
                    result.clone(),
                    result.lock().inner.root_dir(),
                    root_inode,
                    this,
                )
            },
            Reference::root(),
        );
        *result.root_dir.lock() = Some(root_dir);
        Ok(Filesystem::new(result))
    }
}

impl FatFilesystem {
    pub(crate) fn lock(&self) -> MutexGuard<'_, FatFilesystemInner> {
        self.inner.lock()
    }
}

impl FilesystemOps for FatFilesystem {
    fn name(&self) -> &str {
        "vfat"
    }

    fn root_dir(&self) -> DirEntry {
        self.root_dir.lock().clone().unwrap()
    }

    fn stat(&self) -> VfsResult<StatFs> {
        let fs = self.inner.lock();
        let stats = fs.inner.stats().map_err(into_vfs_err)?;
        Ok(StatFs {
            fs_type: 0x65735546, // fuse
            block_size: stats.cluster_size() as _,
            blocks: stats.total_clusters() as _,
            blocks_free: stats.free_clusters() as _,
            blocks_available: stats.free_clusters() as _,

            file_count: 0,
            free_file_count: 0,

            name_length: MAX_NAME_LEN as _,
            fragment_size: 0,
            mount_flags: 0,
        })
    }
}
