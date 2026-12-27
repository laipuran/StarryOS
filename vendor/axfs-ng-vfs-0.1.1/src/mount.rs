// Modified by Team 又是内核 (2026) from axfs-ng-vfs 0.1.1 (crates.io).
mod tree;

use alloc::{string::String, sync::Arc, vec, vec::Vec};
use core::{iter, task::Context};

use axpoll::{IoEvents, Pollable};
use inherit_methods_macro::inherit_methods;
pub use tree::{MountPropagation, Mountpoint};

use crate::{
    DeviceId, DirEntry, DirEntrySink, FilesystemOps, Metadata, MetadataUpdate, MutexGuard,
    NodeFlags, NodePermission, NodeType, OpenOptions, TypeMap, VfsError, VfsResult,
    path::{DOT, DOTDOT, PathBuf},
};

#[derive(Debug, Clone)]
pub struct Location {
    mountpoint: Arc<Mountpoint>,
    entry: DirEntry,
}

#[inherit_methods(from = "self.entry")]
impl Location {
    pub fn inode(&self) -> u64;

    pub fn filesystem(&self) -> &dyn FilesystemOps;

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> VfsResult<u64>;

    pub fn sync(&self, data_only: bool) -> VfsResult<()>;

    pub fn is_file(&self) -> bool;

    pub fn is_dir(&self) -> bool;

    pub fn node_type(&self) -> NodeType;

    pub fn read_link(&self) -> VfsResult<String>;

    pub fn ioctl(&self, cmd: u32, arg: usize) -> VfsResult<usize>;

    pub fn flags(&self) -> NodeFlags;

    pub fn user_data(&self) -> MutexGuard<'_, TypeMap>;
}

impl Location {
    pub fn new(mountpoint: Arc<Mountpoint>, entry: DirEntry) -> Self {
        Self { mountpoint, entry }
    }

    fn wrap(&self, entry: DirEntry) -> Self {
        Self::new(self.mountpoint.clone(), entry)
    }

    pub fn mountpoint(&self) -> &Arc<Mountpoint> {
        &self.mountpoint
    }

    pub fn entry(&self) -> &DirEntry {
        &self.entry
    }

    pub fn is_root_of_mount(&self) -> bool {
        self.entry.ptr_eq(&self.mountpoint.root)
    }

    pub fn name(&self) -> String {
        if self.is_root_of_mount() {
            self.mountpoint.attachment_name().unwrap_or_default()
        } else {
            String::from(self.entry.name())
        }
    }

    pub fn parent(&self) -> Option<Self> {
        if !self.is_root_of_mount() {
            return Some(self.wrap(self.entry.parent().unwrap()));
        }
        self.mountpoint.location()?.parent()
    }

    pub fn is_read_only(&self) -> bool {
        self.mountpoint.is_read_only()
    }

    pub fn update_metadata(&self, update: MetadataUpdate) -> VfsResult<()> {
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        self.entry.update_metadata(update)
    }

    pub fn get_xattr(&self, name: &str) -> VfsResult<Vec<u8>> {
        self.entry.get_xattr(name)
    }

    pub fn list_xattrs(&self) -> VfsResult<Vec<String>> {
        self.entry.list_xattrs()
    }

    pub fn set_xattr(&self, name: &str, value: &[u8], flags: u32) -> VfsResult<()> {
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        self.entry.set_xattr(name, value, flags)
    }

    pub fn remove_xattr(&self, name: &str) -> VfsResult<()> {
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        self.entry.remove_xattr(name)
    }

    pub fn is_root(&self) -> bool {
        self.mountpoint.is_root() && self.is_root_of_mount()
    }

    pub fn check_is_dir(&self) -> VfsResult<()> {
        self.entry.as_dir().map(|_| ())
    }

    pub fn check_is_file(&self) -> VfsResult<()> {
        self.entry.as_file().map(|_| ())
    }

    pub fn metadata(&self) -> VfsResult<Metadata> {
        let mut metadata = self.entry.metadata()?;
        metadata.device = self.mountpoint.device();
        Ok(metadata)
    }

    pub fn absolute_path(&self) -> VfsResult<PathBuf> {
        let mut components = vec![];
        let mut cur = self.clone();
        loop {
            if !cur.name().is_empty() {
                components.push(String::from(cur.name()));
            }
            let Some(parent) = cur.parent() else {
                break;
            };
            cur = parent;
        }
        Ok(iter::once("/")
            .chain(components.iter().map(String::as_str).rev())
            .collect())
    }

    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.mountpoint, &other.mountpoint) && self.entry.ptr_eq(&other.entry)
    }

    pub fn is_mountpoint(&self) -> bool {
        self.mountpoint.child(&self.entry).is_some()
    }

    fn resolve_mountpoint(mut self) -> Self {
        while let Some(child) = self.mountpoint.child(&self.entry) {
            self = child.root_location();
        }
        self
    }

    /// Looks up a cached child entry without touching the filesystem, if the
    /// directory's dentry cache already contains it.
    pub fn lookup_cached_no_follow(&self, name: &str) -> Option<Self> {
        let entry = self.entry.as_dir().ok()?.lookup_cache(name)?;
        Some(Self::new(self.mountpoint.clone(), entry).resolve_mountpoint())
    }

    pub fn lookup_no_follow(&self, name: &str) -> VfsResult<Self> {
        Ok(match name {
            DOT => self.clone(),
            DOTDOT => self.parent().unwrap_or_else(|| self.clone()),
            _ => {
                let loc = Self::new(self.mountpoint.clone(), self.entry.as_dir()?.lookup(name)?);
                loc.resolve_mountpoint()
            }
        })
    }

    pub fn create(
        &self,
        name: &str,
        node_type: NodeType,
        permission: NodePermission,
    ) -> VfsResult<Self> {
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        self.entry
            .as_dir()?
            .create(name, node_type, permission)
            .map(|entry| self.wrap(entry))
    }

    pub fn create_with_rdev(
        &self,
        name: &str,
        node_type: NodeType,
        permission: NodePermission,
        rdev: DeviceId,
    ) -> VfsResult<Self> {
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        self.entry
            .as_dir()?
            .create_with_rdev(name, node_type, permission, rdev)
            .map(|entry| self.wrap(entry))
    }

    pub fn link(&self, name: &str, node: &Self) -> VfsResult<Self> {
        if !Arc::ptr_eq(&self.mountpoint, &node.mountpoint) {
            return Err(VfsError::CrossesDevices);
        }
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        self.entry
            .as_dir()?
            .link(name, &node.entry)
            .map(|entry| self.wrap(entry))
    }

    pub fn rename(&self, src_name: &str, dst_dir: &Self, dst_name: &str) -> VfsResult<()> {
        if !Arc::ptr_eq(&self.mountpoint, &dst_dir.mountpoint) {
            return Err(VfsError::CrossesDevices);
        }
        if self.is_read_only() || dst_dir.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        let src = self.entry.as_dir()?.lookup(src_name)?;
        if src.is_ancestor_of(&dst_dir.entry)? {
            return Err(VfsError::InvalidInput);
        }
        if self.backing_tree_busy(&src)
            || dst_dir
                .entry
                .as_dir()?
                .lookup(dst_name)
                .is_ok_and(|dst| dst_dir.backing_tree_busy(&dst))
        {
            return Err(VfsError::ResourceBusy);
        }
        self.entry
            .as_dir()?
            .rename(src_name, dst_dir.entry.as_dir()?, dst_name)
    }

    pub fn unlink(&self, name: &str, is_dir: bool) -> VfsResult<()> {
        if self.is_read_only() {
            return Err(VfsError::ReadOnlyFilesystem);
        }
        let dir = self.entry.as_dir()?;
        dir.unlink_with_check(name, is_dir, |entry| {
            if self.backing_tree_busy(entry) {
                Err(VfsError::ResourceBusy)
            } else {
                Ok(())
            }
        })
    }

    pub fn open_file(&self, name: &str, options: &OpenOptions) -> VfsResult<Location> {
        let dir = self.entry.as_dir()?;
        if self.is_read_only() && (options.create || options.create_new) {
            match dir.lookup(name) {
                Ok(_) if options.create_new => return Err(VfsError::AlreadyExists),
                Ok(_) => {}
                Err(_) => return Err(VfsError::ReadOnlyFilesystem),
            }
        }
        dir.open_file(name, options)
            .map(|entry| self.wrap(entry).resolve_mountpoint())
    }

    pub fn read_dir(&self, offset: u64, sink: &mut dyn DirEntrySink) -> VfsResult<usize> {
        self.entry.as_dir()?.read_dir(offset, sink)
    }
}

#[inherit_methods(from = "self.entry")]
impl Pollable for Location {
    fn poll(&self) -> IoEvents;

    fn register(&self, context: &mut Context<'_>, events: IoEvents);

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents);
}
