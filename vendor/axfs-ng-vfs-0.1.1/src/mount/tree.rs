use alloc::{
    string::String,
    sync::{Arc, Weak},
    vec,
    vec::Vec,
};
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use hashbrown::HashMap;

use super::Location;
use crate::{DirEntry, Filesystem, Mutex, VfsError, VfsResult};

static TREE: Mutex<()> = Mutex::new(());

fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// How mount and unmount events cross a mount boundary.
#[derive(Clone, Copy)]
pub enum MountPropagation {
    Shared,
    Private,
    Slave,
    Unbindable,
}

#[derive(Debug, Clone, Copy, Default)]
struct Propagation {
    group: Option<u64>,
    master: Option<u64>,
    unbindable: bool,
}

#[derive(Debug)]
struct Superblock {
    root: DirEntry,
    source: String,
    device: u64,
    read_only: AtomicBool,
}

impl Drop for Superblock {
    fn drop(&mut self) {
        self.root.as_dir().unwrap().forget();
    }
}

#[derive(Debug)]
struct Attachment {
    parent: Weak<Mountpoint>,
    entry: DirEntry,
    name: String,
}

#[derive(Debug)]
pub struct Mountpoint {
    pub(super) root: DirEntry,
    superblock: Arc<Superblock>,
    attachment: Mutex<Option<Attachment>>,
    children: Mutex<HashMap<usize, Arc<Self>>>,
    has_children: AtomicBool,
    propagation: Mutex<Propagation>,
    // All copies originating from one mount event have the same ID.
    event: AtomicU64,
}

impl Mountpoint {
    pub fn new_root(fs: &Filesystem) -> Arc<Self> {
        let root = fs.root_dir();
        let device = next_id();
        Arc::new(Self {
            superblock: Arc::new(Superblock {
                root: root.clone(),
                source: fs.name().into(),
                device,
                read_only: AtomicBool::new(false),
            }),
            root,
            attachment: Mutex::new(None),
            children: Mutex::default(),
            has_children: AtomicBool::new(false),
            propagation: Mutex::default(),
            event: AtomicU64::new(device),
        })
    }

    fn new_child(
        target: &Location,
        root: DirEntry,
        superblock: Arc<Superblock>,
        propagation: Propagation,
        event: u64,
    ) -> Arc<Self> {
        Arc::new(Self {
            root,
            superblock,
            attachment: Mutex::new(Some(Attachment {
                parent: Arc::downgrade(&target.mountpoint),
                entry: target.entry.clone(),
                name: target.name(),
            })),
            children: Mutex::default(),
            has_children: AtomicBool::new(false),
            propagation: Mutex::new(propagation),
            event: AtomicU64::new(event),
        })
    }

    pub fn root_location(self: &Arc<Self>) -> Location {
        Location::new(self.clone(), self.root.clone())
    }

    pub fn location(&self) -> Option<Location> {
        let at = self.attachment.lock();
        let at = at.as_ref()?;
        Some(Location::new(at.parent.upgrade()?, at.entry.clone()))
    }

    pub(super) fn attachment_entry(&self) -> Option<DirEntry> {
        self.attachment.lock().as_ref().map(|at| at.entry.clone())
    }

    pub(super) fn attachment_name(&self) -> Option<String> {
        self.attachment.lock().as_ref().map(|at| at.name.clone())
    }

    pub fn is_root(&self) -> bool {
        self.attachment.lock().is_none()
    }

    pub fn device(self: &Arc<Self>) -> u64 {
        self.superblock.device
    }

    pub fn source(&self) -> &str {
        &self.superblock.source
    }

    pub fn is_read_only(&self) -> bool {
        self.superblock.read_only.load(Ordering::Acquire)
    }

    pub fn set_read_only(&self, read_only: bool) {
        self.superblock
            .read_only
            .store(read_only, Ordering::Release);
    }

    pub(super) fn child(&self, entry: &DirEntry) -> Option<Arc<Self>> {
        if !self.has_children.load(Ordering::Acquire) {
            return None;
        }
        self.children.lock().get(&entry.as_ptr()).cloned()
    }

    fn add_child(&self, entry: &DirEntry, mount: Arc<Self>) {
        let prev = self.children.lock().insert(entry.as_ptr(), mount);
        if prev.is_none() {
            entry.inc_mount_ref();
        }
        self.has_children.store(true, Ordering::Release);
    }

    fn remove_child(&self, entry: &DirEntry) -> Option<Arc<Self>> {
        let mut children = self.children.lock();
        let removed = children.remove(&entry.as_ptr());
        if removed.is_some() {
            entry.dec_mount_ref();
        }
        if children.is_empty() {
            self.has_children.store(false, Ordering::Release);
        }
        removed
    }

    fn namespace_root(self: &Arc<Self>) -> Arc<Self> {
        let mut node = self.clone();
        while let Some(parent) = node.location() {
            node = parent.mountpoint;
        }
        node
    }

    fn subtree(self: &Arc<Self>) -> Vec<Arc<Self>> {
        let mut mounts = vec![self.clone()];
        let mut index = 0;
        while index < mounts.len() {
            let parent = mounts[index].clone();
            if parent.has_children.load(Ordering::Acquire) {
                mounts.extend(parent.children.lock().values().cloned());
            }
            index += 1;
        }
        mounts
    }

    pub fn mounts(self: &Arc<Self>) -> Vec<Location> {
        let _tree = TREE.lock();
        self.subtree().iter().map(Self::root_location).collect()
    }

    fn peers_and_slaves(self: &Arc<Self>) -> Vec<(Arc<Self>, u64)> {
        let Some(group) = self.propagation.lock().group else {
            return Vec::new();
        };
        let mounts = self.namespace_root().subtree();
        let mut result = Vec::new();
        let mut groups = vec![group];
        let mut index = 0;
        while index < groups.len() {
            let group = groups[index];
            for mount in &mounts {
                let prop = *mount.propagation.lock();
                if prop.group == Some(group) && !Arc::ptr_eq(mount, self) {
                    result.push((mount.clone(), group));
                } else if prop.group.is_none() && prop.master == Some(group) {
                    result.push((mount.clone(), group));
                }
                if prop.master == Some(group)
                    && let Some(slave) = prop.group
                    && !groups.contains(&slave)
                {
                    groups.push(slave);
                }
            }
            index += 1;
        }
        result
    }

    fn install(self: &Arc<Self>) {
        let target = self.location().unwrap();
        target.mountpoint.add_child(&target.entry, self.clone());
    }

    fn clone_submounts(self: &Arc<Self>, source: &Location) -> VfsResult<()> {
        let mut pending = vec![(source.clone(), self.clone())];
        while let Some((src, dst)) = pending.pop() {
            for child in src.mountpoint.children.lock().values() {
                let propagation = *child.propagation.lock();
                let Some(entry) = child.attachment_entry() else {
                    continue;
                };
                if propagation.unbindable || !src.entry.is_ancestor_of(&entry)? {
                    continue;
                }
                let target = Location::new(dst.clone(), entry.clone());
                let clone = Self::new_child(
                    &target,
                    child.root.clone(),
                    child.superblock.clone(),
                    propagation,
                    child.event.load(Ordering::Relaxed),
                );
                clone.install();
                pending.push((child.root_location(), clone));
            }
        }
        Ok(())
    }
}

impl Location {
    pub(super) fn backing_tree_busy(&self, entry: &DirEntry) -> bool {
        if !entry.has_mount_ref() {
            return false;
        }
        self.mountpoint
            .namespace_root()
            .subtree()
            .iter()
            .filter_map(|mount| mount.attachment_entry())
            .any(|at| entry.is_ancestor_of(&at).unwrap_or(false))
    }

    /// Mounts a new filesystem at this location.
    pub fn mount(&self, fs: &Filesystem) -> VfsResult<Arc<Mountpoint>> {
        self.mount_with_source(fs, fs.name())
    }

    /// Mounts a new filesystem with the source name reported in the mount table.
    pub fn mount_with_source(&self, fs: &Filesystem, source: &str) -> VfsResult<Arc<Mountpoint>> {
        self.mount_with_options(fs, source, false)
    }

    /// Mounts a new filesystem with explicit source name and read-only flag.
    pub fn mount_with_options(
        &self,
        fs: &Filesystem,
        source: &str,
        read_only: bool,
    ) -> VfsResult<Arc<Mountpoint>> {
        crate::bump_namespace_generation();
        self.check_is_dir()?;
        let root = fs.root_dir();
        let result = self.attach(
            root.clone(),
            Arc::new(Superblock {
                root,
                source: source.into(),
                device: next_id(),
                read_only: AtomicBool::new(read_only),
            }),
            None,
        );
        crate::bump_namespace_generation();
        result
    }

    /// Mounts another view of the source, optionally including its submounts.
    pub fn bind(&self, source: &Location, recursive: bool) -> VfsResult<Arc<Mountpoint>> {
        crate::bump_namespace_generation();
        if self.is_dir() != source.is_dir() {
            return Err(VfsError::NotADirectory);
        }
        let result = self.attach(
            source.entry.clone(),
            source.mountpoint.superblock.clone(),
            Some((source, recursive)),
        );
        crate::bump_namespace_generation();
        result
    }

    fn attach(
        &self,
        root: DirEntry,
        superblock: Arc<Superblock>,
        bind: Option<(&Location, bool)>,
    ) -> VfsResult<Arc<Mountpoint>> {
        let _tree = TREE.lock();
        let prop = bind.map_or_else(Propagation::default, |(source, _)| {
            *source.mountpoint.propagation.lock()
        });
        if prop.unbindable {
            return Err(VfsError::InvalidInput);
        }
        if self.is_mountpoint() {
            return Err(VfsError::ResourceBusy);
        }
        let (prop, copies) = self.propagation_plan(prop)?;
        let event = next_id();
        let mount = Mountpoint::new_child(self, root.clone(), superblock.clone(), prop, event);
        let mut mounts = vec![mount.clone()];
        for (target, prop) in copies {
            mounts.push(Mountpoint::new_child(
                &target,
                root.clone(),
                superblock.clone(),
                prop,
                event,
            ));
        }
        if let Some((source, true)) = bind {
            for mount in &mounts {
                mount.clone_submounts(source)?;
            }
        }
        for mount in &mounts {
            mount.install();
        }
        Ok(mount)
    }

    /// Computes the propagation relationship for a new mount rooted at `self`,
    /// returning the source's propagation and the target locations for every
    /// propagated copy.
    fn propagation_plan(
        &self,
        mut prop: Propagation,
    ) -> VfsResult<(Propagation, Vec<(Location, Propagation)>)> {
        let Some(target_group) = self.mountpoint.propagation.lock().group else {
            return Ok((prop, Vec::new()));
        };
        if prop.group.is_none() {
            prop.group = Some(next_id());
        }
        let mut groups = HashMap::new();
        groups.insert(target_group, prop.group.unwrap());
        let mut peers = Vec::new();
        for (peer, group) in self.mountpoint.peers_and_slaves() {
            if !peer.root.is_ancestor_of(&self.entry)? {
                continue;
            }
            peers.push((peer, group));
        }
        // Allocate new peer-group IDs before constructing any propagated
        // mount so shared slaves can resolve their master regardless of
        // mount traversal order.
        for (peer, _) in &peers {
            let peer_prop = *peer.propagation.lock();
            if let Some(group) = peer_prop.group {
                groups.entry(group).or_insert_with(next_id);
            }
        }
        let mut copies = Vec::with_capacity(peers.len());
        for (peer, group) in peers {
            let peer_prop = *peer.propagation.lock();
            let copy_prop = if group == target_group && peer_prop.group.is_some() {
                prop
            } else {
                Propagation {
                    group: peer_prop
                        .group
                        .map(|g| *groups.entry(g).or_insert_with(next_id)),
                    master: peer_prop.master.and_then(|g| groups.get(&g).copied()),
                    unbindable: false,
                }
            };
            let target = Location::new(peer, self.entry.clone()).resolve_mountpoint();
            copies.push((target, copy_prop));
        }
        Ok((prop, copies))
    }

    /// Moves the mount rooted at `source` to this location.
    pub fn move_mount(&self, source: &Location) -> VfsResult<()> {
        if !source.is_root_of_mount() {
            return Err(VfsError::InvalidInput);
        }
        if self.is_dir() != source.is_dir() {
            return Err(VfsError::InvalidInput);
        }
        let _tree = TREE.lock();
        let old = source.mountpoint.clone();
        let old_location = old.location().ok_or(VfsError::InvalidInput)?;
        if old_location.mountpoint.propagation.lock().group.is_some() {
            return Err(VfsError::InvalidInput);
        }
        if self.is_mountpoint() {
            return Err(VfsError::ResourceBusy);
        }
        let mut ancestor = Some(self.mountpoint.clone());
        while let Some(mount) = ancestor {
            if Arc::ptr_eq(&mount, &old) {
                return Err(VfsError::FilesystemLoop);
            }
            ancestor = mount.location().map(|location| location.mountpoint);
        }
        let target_group = self.mountpoint.propagation.lock().group;
        if target_group.is_some()
            && old
                .subtree()
                .iter()
                .any(|mount| mount.propagation.lock().unbindable)
        {
            return Err(VfsError::InvalidInput);
        }
        let source_prop = *old.propagation.lock();
        let (prop, copies) = self.propagation_plan(source_prop)?;
        if target_group.is_some() {
            *old.propagation.lock() = prop;
            for mount in old.subtree().iter().skip(1) {
                let mut child_prop = *mount.propagation.lock();
                if child_prop.group.is_none() {
                    child_prop.group = Some(next_id());
                    *mount.propagation.lock() = child_prop;
                }
            }
        }
        let event = next_id();
        old.event.store(event, Ordering::Relaxed);
        let source_root = old.root_location();
        let mut new_copies = Vec::with_capacity(copies.len());
        for (target, copy_prop) in copies {
            let copy = Mountpoint::new_child(
                &target,
                old.root.clone(),
                old.superblock.clone(),
                copy_prop,
                event,
            );
            copy.clone_submounts(&source_root)?;
            new_copies.push(copy);
        }
        old_location
            .mountpoint
            .remove_child(&old_location.entry);
        let name = self.name();
        *old.attachment.lock() = Some(Attachment {
            parent: Arc::downgrade(&self.mountpoint),
            entry: self.entry.clone(),
            name,
        });
        old.install();
        for copy in new_copies {
            copy.install();
        }
        Ok(())
    }

    pub fn set_mount_propagation(&self, kind: MountPropagation, recursive: bool) -> VfsResult<()> {
        if !self.is_root_of_mount() {
            return Err(VfsError::InvalidInput);
        }
        let _tree = TREE.lock();
        let mounts = if recursive {
            self.mountpoint.subtree()
        } else {
            vec![self.mountpoint.clone()]
        };
        let namespace = matches!(kind, MountPropagation::Slave)
            .then(|| self.mountpoint.namespace_root().subtree());
        for mount in mounts {
            let old = *mount.propagation.lock();
            let prop = match kind {
                MountPropagation::Shared => Propagation {
                    group: Some(old.group.unwrap_or_else(next_id)),
                    master: old.master,
                    unbindable: false,
                },
                MountPropagation::Private => Propagation::default(),
                MountPropagation::Unbindable => Propagation {
                    unbindable: true,
                    ..Propagation::default()
                },
                MountPropagation::Slave => {
                    let master = old.group.filter(|group| {
                        namespace.as_ref().unwrap().iter().any(|peer| {
                            !Arc::ptr_eq(peer, &mount)
                                && peer.propagation.lock().group == Some(*group)
                        })
                    });
                    Propagation {
                        master: master.or(old.master),
                        ..Propagation::default()
                    }
                }
            };
            *mount.propagation.lock() = prop;
        }
        Ok(())
    }

    pub fn unmount(&self) -> VfsResult<()> {
        crate::bump_namespace_generation();
        if !self.is_root_of_mount() {
            return Err(VfsError::InvalidInput);
        }
        let tree = TREE.lock();
        let target = self.mountpoint.location().ok_or(VfsError::InvalidInput)?;
        if !target
            .mountpoint
            .child(&target.entry)
            .is_some_and(|child| Arc::ptr_eq(&child, &self.mountpoint))
        {
            return Err(VfsError::InvalidInput);
        }
        let mut mounts = vec![self.mountpoint.clone()];
        for (peer, _) in target.mountpoint.peers_and_slaves() {
            if let Some(child) = peer.child(&target.entry)
                && child.event.load(Ordering::Relaxed)
                    == self.mountpoint.event.load(Ordering::Relaxed)
            {
                mounts.push(child);
            }
        }
        if mounts.iter().any(|mount| {
            mount
                .children
                .lock()
                .values()
                .any(|child| !mounts.iter().any(|other| Arc::ptr_eq(other, child)))
        }) {
            return Err(VfsError::ResourceBusy);
        }
        for mount in &mounts {
            let target = mount.location().unwrap();
            target.mountpoint.remove_child(&target.entry);
        }
        drop(tree);
        Ok(())
    }

    pub fn unmount_all(&self) -> VfsResult<()> {
        crate::bump_namespace_generation();
        if !self.is_root_of_mount() {
            return Err(VfsError::InvalidInput);
        }
        let tree = TREE.lock();
        let mounts = self.mountpoint.subtree();
        for mount in mounts.iter().rev() {
            if let Some(target) = mount.location() {
                target.mountpoint.remove_child(&target.entry);
            }
        }
        drop(tree);
        self.entry.as_dir()?.forget();
        Ok(())
    }
}
