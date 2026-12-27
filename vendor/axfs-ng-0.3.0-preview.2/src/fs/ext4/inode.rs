// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
use alloc::{borrow::ToOwned, string::String, sync::Arc};
use core::{any::Any, task::Context};

use axfs_ng_vfs::{
    DeviceId, FileLengthCache, DirEntry, DirEntrySink, DirNode, DirNodeOps, FileNode, FileNodeOps,
    FilesystemOps, Metadata, MetadataUpdate, NodeFlags, NodeOps, NodePermission, NodeType,
    NodeUserData, Reference, VfsError, VfsResult, WeakDirEntry,
};
use axpoll::{IoEvents, Pollable};
use lwext4_rust::{FileAttr, InodeType};

use super::{
    Ext4Filesystem, InodeCacheState,
    util::{LwExt4Filesystem, into_vfs_err, into_vfs_type},
};

pub struct Inode {
    fs: Arc<Ext4Filesystem>,
    ino: u32,
    this: Option<WeakDirEntry>,
    cache: Arc<InodeCacheState>,
    cache_length: bool,
}

fn metadata_from_attr(ino: u32, attr: &FileAttr, size: u64) -> Metadata {
    Metadata {
        inode: ino as _,
        device: attr.device,
        nlink: attr.nlink,
        mode: NodePermission::from_bits_truncate(attr.mode as u16),
        node_type: into_vfs_type(attr.node_type),
        uid: attr.uid,
        gid: attr.gid,
        size,
        block_size: attr.block_size,
        blocks: attr.blocks,
        rdev: DeviceId::default(),
        atime: attr.atime,
        mtime: attr.mtime,
        ctime: attr.ctime,
    }
}

impl Inode {
    pub(crate) fn new(
        fs: Arc<Ext4Filesystem>,
        ino: u32,
        this: Option<WeakDirEntry>,
        cache_length: bool,
    ) -> Arc<Self> {
        let cache = fs.inode_cache_state(ino);
        Self::new_with_cache(fs, ino, this, cache_length, cache)
    }

    pub(crate) fn new_with_cache(
        fs: Arc<Ext4Filesystem>,
        ino: u32,
        this: Option<WeakDirEntry>,
        cache_length: bool,
        cache: Arc<InodeCacheState>,
    ) -> Arc<Self> {
        Arc::new(Self {
            fs,
            ino,
            this,
            cache,
            cache_length,
        })
    }

    pub(crate) fn cache_state(&self) -> &Arc<InodeCacheState> {
        &self.cache
    }

    fn create_entry(&self, entry: &lwext4_rust::DirEntry, name: impl Into<String>) -> DirEntry {
        let reference = Reference::new(
            self.this.as_ref().and_then(WeakDirEntry::upgrade),
            name.into(),
        );
        let inode_type = entry.inode_type();
        if inode_type == InodeType::Directory {
            DirEntry::new_dir(
                |this| {
                    DirNode::new(Inode::new(
                        self.fs.clone(),
                        entry.ino(),
                        Some(this),
                        false,
                    ))
                },
                reference,
            )
        } else {
            DirEntry::new_file(
                FileNode::new(Inode::new(
                    self.fs.clone(),
                    entry.ino(),
                    None,
                    inode_type == InodeType::RegularFile,
                )),
                into_vfs_type(inode_type),
                reference,
            )
        }
    }

    fn lookup_locked(&self, fs: &mut LwExt4Filesystem, name: &str) -> VfsResult<DirEntry> {
        if self.fs.has_negative_lookup(self.ino, name) {
            return Err(VfsError::NotFound);
        }
        match fs.lookup(self.ino, name) {
            Ok(mut result) => {
                let entry = result.entry();
                Ok(self.create_entry(&entry, name))
            }
            Err(err) => {
                let err = into_vfs_err(err);
                if err == VfsError::NotFound {
                    self.fs.remember_negative_lookup(self.ino, name);
                }
                Err(err)
            }
        }
    }

    fn update_ctime_locked(&self, fs: &mut LwExt4Filesystem, ino: u32) -> VfsResult<()> {
        fs.with_inode_ref(ino, |ino| {
            ino.update_ctime();
            Ok(())
        })
        .map_err(into_vfs_err)?;
        self.fs.invalidate_metadata_for_inode(ino);
        Ok(())
    }

    #[inline]
    fn invalidate_other_length_if_retired(&self) {
        if self.cache.has_retired_generation() {
            self.fs
                .invalidate_other_inode_length(self.ino, &self.cache);
        }
    }

    #[inline(never)]
    fn len_slow(&self) -> VfsResult<u64> {
        if !self.cache_length {
            return self
                .fs
                .lock()
                .with_inode_ref(self.ino, |inode| Ok(inode.size()))
                .map_err(into_vfs_err);
        }
        let mut fs = self.fs.lock();
        if let Some(len) = self.cache.cached_len() {
            return Ok(len);
        }
        let len = fs
            .with_inode_ref(self.ino, |inode| Ok(inode.size()))
            .map_err(into_vfs_err)?;
        self.cache.set_cached_len(len);
        Ok(len)
    }

    #[inline(never)]
    fn set_len_deferred_slow(&self, len: u64) -> VfsResult<()> {
        if !self.cache_length {
            return self.set_len(len);
        }
        let old_len = match self.cache.cached_len() {
            Some(old_len) => old_len,
            None => {
                if !self.cache.is_valid() {
                    return self.set_len(len);
                }
                self.len()?
            }
        };
        if len <= old_len {
            return self.set_len(len);
        }
        self.cache.set_cached_len(len);
        self.invalidate_other_length_if_retired();
        Ok(())
    }
}

impl NodeOps for Inode {
    fn inode(&self) -> u64 {
        self.ino as _
    }

    fn metadata(&self) -> VfsResult<Metadata> {
        if let Some(metadata) = self.cache.cached_metadata() {
            return Ok(metadata);
        }
        let mut fs = self.fs.lock();
        if let Some(metadata) = self.cache.cached_metadata() {
            return Ok(metadata);
        }
        let mut attr = FileAttr::default();
        fs.get_attr(self.ino, &mut attr).map_err(into_vfs_err)?;
        let size = if self.cache_length {
            self.cache.cached_len().unwrap_or(attr.size)
        } else {
            attr.size
        };
        let metadata = metadata_from_attr(self.ino, &attr, size);
        self.cache.set_cached_metadata(metadata.clone());
        Ok(metadata)
    }

    fn update_metadata(&self, update: MetadataUpdate) -> VfsResult<()> {
        let mut fs = self.fs.lock();
        let result = fs
            .with_inode_ref(self.ino, |inode| {
                if let Some(mode) = update.mode {
                    inode.set_mode((inode.mode() & !0xfff) | (mode.bits() as u32));
                }
                if let Some((uid, gid)) = update.owner {
                    inode.set_owner(uid as _, gid as _);
                }
                if let Some(atime) = update.atime {
                    inode.set_atime(&atime);
                }
                if let Some(mtime) = update.mtime {
                    inode.set_mtime(&mtime);
                }
                inode.update_ctime();
                Ok(())
            })
            .map_err(into_vfs_err);
        self.cache.invalidate_metadata();
        result
    }

    fn len(&self) -> VfsResult<u64> {
        if self.cache_length {
            if let Some(len) = self.cache.cached_len() {
                return Ok(len);
            }
        }
        self.len_slow()
    }

    fn filesystem(&self) -> &dyn FilesystemOps {
        &*self.fs
    }

    fn sync(&self, _data_only: bool) -> VfsResult<()> {
        self.fs.lock().flush().map_err(into_vfs_err)
    }

    fn into_any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync> {
        self
    }

    fn flags(&self) -> NodeFlags {
        NodeFlags::BLOCKING
    }

    fn shared_user_data(&self) -> Option<&NodeUserData> {
        Some(self.cache.user_data())
    }
}

impl FileNodeOps for Inode {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> VfsResult<usize> {
        self.fs
            .lock()
            .read_at(self.ino, buf, offset)
            .map_err(into_vfs_err)
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> VfsResult<usize> {
        let mut fs = self.fs.lock();
        let old_len = self.cache.cached_len();
        let result = fs.write_at_with_attr(self.ino, buf, offset);
        self.invalidate_other_length_if_retired();
        match result {
            Ok((written, attr)) => {
                let end = offset.saturating_add(written as u64);
                let new_len = old_len.map_or(attr.size, |old| old.max(end));
                let size = if self.cache_length { new_len } else { attr.size };
                if self.cache.is_valid() {
                    self.cache
                        .set_cached_metadata(metadata_from_attr(self.ino, &attr, size));
                }
                if let Some(old_len) = old_len {
                    self.cache.set_cached_len(old_len.max(end));
                }
                Ok(written)
            }
            Err(err) => {
                self.cache.invalidate_metadata();
                Err(into_vfs_err(err))
            }
        }
    }

    fn append(&self, buf: &[u8]) -> VfsResult<(usize, u64)> {
        let mut fs = self.fs.lock();
        let length = fs
            .with_inode_ref(self.ino, |inode| Ok(inode.size()))
            .map_err(into_vfs_err)?;
        let result = fs.write_at_with_attr(self.ino, buf, length);
        self.invalidate_other_length_if_retired();
        match result {
            Ok((written, attr)) => {
                let end = length.saturating_add(written as u64);
                let size = if self.cache_length { end } else { attr.size };
                if self.cache.is_valid() {
                    self.cache
                        .set_cached_metadata(metadata_from_attr(self.ino, &attr, size));
                }
                self.cache.set_cached_len(end);
                Ok((written, end))
            }
            Err(err) => {
                self.cache.invalidate_metadata();
                Err(into_vfs_err(err))
            }
        }
    }

    fn set_len(&self, len: u64) -> VfsResult<()> {
        let mut fs = self.fs.lock();
        let result = fs.set_len(self.ino, len);
        self.cache.invalidate_metadata();
        self.invalidate_other_length_if_retired();
        if result.is_ok() {
            self.cache.set_cached_len(len);
        }
        // On failure keep the previous logical length for retry.
        result.map_err(into_vfs_err)
    }

    fn set_len_deferred(&self, len: u64) -> VfsResult<()> {
        if self.cache_length
            && let Some(old_len) = self.cache.cached_len()
            && len > old_len
        {
            self.cache.update_cached_len_unchecked(len);
            if !self.cache.has_retired_generation() {
                return Ok(());
            }
            self.invalidate_other_length_if_retired();
            return Ok(());
        }
        self.set_len_deferred_slow(len)
    }

    fn length_cache(&self) -> Option<Arc<FileLengthCache>> {
        if self.cache_length {
            Some(self.cache.length_cache())
        } else {
            None
        }
    }

    fn notify_retired_len_update(&self) {
        self.invalidate_other_length_if_retired();
    }

    fn supports_deferred_len(&self) -> bool {
        self.cache_length
    }

    fn set_symlink(&self, target: &str) -> VfsResult<()> {
        self.fs
            .lock()
            .set_symlink(self.ino, target.as_bytes())
            .map_err(into_vfs_err)?;
        self.cache.invalidate_metadata();
        Ok(())
    }
}

impl Pollable for Inode {
    fn poll(&self) -> IoEvents {
        IoEvents::IN | IoEvents::OUT
    }

    fn register(&self, _context: &mut Context<'_>, _events: IoEvents) {}
}

impl DirNodeOps for Inode {
    fn read_dir(&self, offset: u64, sink: &mut dyn DirEntrySink) -> VfsResult<usize> {
        let mut fs = self.fs.lock();
        let mut reader = fs.read_dir(self.ino, offset).map_err(into_vfs_err)?;
        let mut count = 0;
        while let Some(entry) = reader.current() {
            let name = core::str::from_utf8(entry.name())
                .map_err(|_| VfsError::InvalidData)?
                .to_owned();
            let ino = entry.ino() as u64;
            let node_type = into_vfs_type(entry.inode_type());
            reader.step().map_err(into_vfs_err)?;
            if !sink.accept(&name, ino, node_type, reader.offset()) {
                break;
            }
            count += 1;
        }
        Ok(count)
    }

    fn lookup(&self, name: &str) -> VfsResult<DirEntry> {
        let mut fs = self.fs.lock();
        self.lookup_locked(&mut fs, name)
    }

    fn create(
        &self,
        name: &str,
        node_type: NodeType,
        permission: NodePermission,
    ) -> VfsResult<DirEntry> {
        let inode_type = match node_type {
            NodeType::Fifo => InodeType::Fifo,
            NodeType::CharacterDevice => InodeType::CharacterDevice,
            NodeType::Directory => InodeType::Directory,
            NodeType::BlockDevice => InodeType::BlockDevice,
            NodeType::RegularFile => InodeType::RegularFile,
            NodeType::Symlink => InodeType::Symlink,
            NodeType::Socket => InodeType::Socket,
            NodeType::Unknown => {
                return Err(VfsError::InvalidData);
            }
        };
        let mut fs = self.fs.lock();
        let (ino, attr, parent_changed) = fs
            .create_tracked(self.ino, name, inode_type, permission.bits() as _)
            .map_err(into_vfs_err)?;
        drop(fs);
        if parent_changed {
            self.cache.invalidate_metadata();
        }

        let is_file = node_type == NodeType::RegularFile;
        let size = if is_file { 0 } else { attr.size };
        let metadata = metadata_from_attr(ino, &attr, size);
        let inode_cache =
            self.fs
                .create_inode_cache_state(self.ino, ino, metadata, is_file.then_some(0));

        let reference = Reference::new(
            self.this.as_ref().and_then(WeakDirEntry::upgrade),
            name.to_owned(),
        );
        Ok(if node_type == NodeType::Directory {
            DirEntry::new_dir(
                |this| {
                    DirNode::new(Inode::new_with_cache(
                        self.fs.clone(),
                        ino,
                        Some(this),
                        false,
                        inode_cache,
                    ))
                },
                reference,
            )
        } else {
            DirEntry::new_file(
                FileNode::new(Inode::new_with_cache(
                    self.fs.clone(),
                    ino,
                    None,
                    is_file,
                    inode_cache,
                )),
                node_type,
                reference,
            )
        })
    }

    fn link(&self, name: &str, node: &DirEntry) -> VfsResult<DirEntry> {
        let mut fs = self.fs.lock();
        fs.link(self.ino, name, node.inode() as _)
            .map_err(into_vfs_err)?;
        self.fs.invalidate_negative_lookup(self.ino);
        self.update_ctime_locked(&mut fs, node.inode() as _)?;
        self.cache.invalidate_metadata();
        self.lookup_locked(&mut fs, name)
    }

    fn unlink(&self, name: &str) -> VfsResult<()> {
        let mut fs = self.fs.lock();
        let (child_ino, nlink, is_dir) = fs
            .unlink(self.ino, name)
            .map_err(into_vfs_err)?;
        self.cache.invalidate_metadata();
        self.fs.finish_unlink(self.ino, child_ino, is_dir, nlink);
        Ok(())
    }

    fn rename(&self, src_name: &str, dst_dir: &DirNode, dst_name: &str) -> VfsResult<()> {
        let dst_dir: Arc<Self> = dst_dir.downcast().map_err(|_| VfsError::InvalidInput)?;
        let mut fs = self.fs.lock();
        let src_ino = fs
            .lookup(self.ino, src_name)
            .map_err(into_vfs_err)?
            .entry()
            .ino();
        let dst = match fs.lookup(dst_dir.ino, dst_name) {
            Ok(mut result) => {
                let ino = result.entry().ino();
                let (nlink, is_dir) = fs
                    .with_inode_ref(ino, |inode| Ok((inode.nlink(), inode.is_dir())))
                    .map_err(into_vfs_err)?;
                Some((ino, nlink, is_dir))
            }
            Err(_) => None,
        };
        fs.rename(self.ino, src_name, dst_dir.ino, dst_name)
            .map_err(into_vfs_err)?;
        self.fs.invalidate_negative_lookup(self.ino);
        self.fs.invalidate_negative_lookup(dst_dir.ino);
        self.cache.invalidate_metadata();
        dst_dir.cache.invalidate_metadata();
        self.fs.invalidate_metadata_for_inode(src_ino);
        if let Some((dst_ino, nlink, is_dir)) = dst
            && dst_ino != src_ino
        {
            if is_dir || nlink <= 1 {
                self.fs.reset_inode_cache(dst_ino);
            } else {
                self.fs.invalidate_inode_cache(dst_ino);
                self.fs.invalidate_metadata_for_inode(dst_ino);
            }
        }
        Ok(())
    }
}
