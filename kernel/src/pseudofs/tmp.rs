// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{borrow::ToOwned, string::String, sync::Arc, vec::Vec};
use core::{
    any::Any,
    borrow::Borrow,
    cmp::Ordering,
    sync::atomic::{AtomicU64, Ordering as AtomicOrdering},
    task::Context,
    time::Duration,
};

use axfs_ng_vfs::{
    DeviceId, DirEntry, DirEntrySink, DirNode, DirNodeOps, FileNode, FileNodeOps, Filesystem,
    FilesystemOps, Metadata, MetadataUpdate, NodeFlags, NodeOps, NodePermission, NodeType,
    NodeUserData, PageCharge, Reference, StatFs, TypeMap, VfsError, VfsResult, WeakDirEntry,
    XATTR_CREATE, XATTR_REPLACE,
};
use axpoll::{IoEvents, Pollable};
use axsync::Mutex;
use hashbrown::HashMap;
use memory_addr::PAGE_SIZE_4K;
use slab::Slab;

use crate::pseudofs::dummy_stat_fs;

#[derive(PartialEq, Eq, Hash, Clone)]
struct FileName(String);

impl PartialOrd for FileName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FileName {
    fn cmp(&self, other: &Self) -> Ordering {
        fn index(s: &str) -> u8 {
            match s {
                "." => 0,
                ".." => 1,
                _ => 2,
            }
        }
        (index(&self.0), &self.0).cmp(&(index(&other.0), &other.0))
    }
}

impl<T> From<T> for FileName
where
    T: Into<String>,
{
    fn from(name: T) -> Self {
        Self(name.into())
    }
}

impl Borrow<str> for FileName {
    fn borrow(&self) -> &str {
        &self.0
    }
}

/// A simple in-memory filesystem that supports basic file operations.
pub struct MemoryFs {
    capacity: Option<(u64, Arc<AtomicU64>)>,
    inodes: Mutex<Slab<Arc<Inode>>>,
    root: Mutex<Option<DirEntry>>,
}

impl MemoryFs {
    /// Creates a new empty memory filesystem.
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Filesystem {
        Self::with_limit(None)
    }

    pub fn with_limit(bytes: Option<u64>) -> Filesystem {
        let fs = Arc::new(Self {
            capacity: bytes.filter(|&n| n != 0).map(|n| {
                let pages = n.div_ceil(PAGE_SIZE_4K as u64);
                (pages, Arc::new(AtomicU64::new(pages)))
            }),
            inodes: Mutex::new(Slab::new()),
            root: Mutex::default(),
        });
        let root_ino = Inode::new(
            &fs,
            None,
            NodeType::Directory,
            NodePermission::from_bits_truncate(0o755),
            DeviceId::default(),
        );
        *fs.root.lock() = Some(DirEntry::new_dir(
            |this| DirNode::new(MemoryNode::new(fs.clone(), root_ino, Some(this))),
            Reference::root(),
        ));
        Filesystem::new(fs)
    }

    fn get(&self, ino: u64) -> Arc<Inode> {
        self.inodes.lock()[ino as usize - 1].clone()
    }
}

impl FilesystemOps for MemoryFs {
    fn name(&self) -> &str {
        "tmpfs"
    }

    fn root_dir(&self) -> DirEntry {
        self.root.lock().clone().unwrap()
    }

    fn stat(&self) -> VfsResult<StatFs> {
        let mut stat = dummy_stat_fs(0x01021994);
        if let Some((total, free)) = &self.capacity {
            stat.block_size = PAGE_SIZE_4K as u32;
            stat.fragment_size = stat.block_size;
            stat.blocks = *total;
            stat.blocks_free = free.load(AtomicOrdering::Relaxed);
            stat.blocks_available = stat.blocks_free;
        }
        Ok(stat)
    }

    fn reserve_page(&self) -> VfsResult<Option<PageCharge>> {
        self.capacity
            .as_ref()
            .map(|(_, free)| PageCharge::reserve(free))
            .transpose()
    }
}

fn release_inode(fs: &MemoryFs, inode: &Arc<Inode>, nlink: u64) {
    let mut inodes = fs.inodes.lock();
    let mut metadata = inode.metadata.lock();
    metadata.nlink -= nlink;
    if metadata.nlink == 0 && Arc::strong_count(inode) == 2 {
        inodes.remove(metadata.inode as usize - 1);
    }
}

#[derive(Default)]
struct FileContent {
    /// The length of the file content.
    ///
    /// We only need to store the length here because we delegate the actual
    /// content management to page cache.
    length: Mutex<u64>,
    symlink: Mutex<Option<String>>,
}

#[derive(Default)]
struct DirContent {
    entries: Mutex<HashMap<FileName, DirEntryRef>>,
    next_id: AtomicU64,
}

struct DirEntryRef {
    inode: InodeRef,
    id: u64,
}

impl DirContent {
    fn insert(
        &self,
        entries: &mut HashMap<FileName, DirEntryRef>,
        name: impl Into<FileName>,
        inode: InodeRef,
    ) -> Option<DirEntryRef> {
        let id = self.next_id.fetch_add(1, AtomicOrdering::Relaxed);
        entries.insert(name.into(), DirEntryRef { inode, id })
    }
}

enum NodeContent {
    File(FileContent),
    Dir(DirContent),
}

struct Inode {
    ino: u64,
    metadata: Mutex<Metadata>,
    content: NodeContent,
    xattrs: Mutex<HashMap<String, Vec<u8>>>,
    user_data: NodeUserData,
}

impl Inode {
    pub fn new(
        fs: &Arc<MemoryFs>,
        parent: Option<u64>,
        node_type: NodeType,
        permission: NodePermission,
        rdev: DeviceId,
    ) -> Arc<Inode> {
        let mut inodes = fs.inodes.lock();
        let entry = inodes.vacant_entry();
        let ino = entry.key() as u64 + 1;
        let metadata = Metadata {
            device: 0,
            inode: ino,
            nlink: 0,
            mode: permission,
            node_type,
            uid: 0,
            gid: 0,
            size: 0,
            block_size: PAGE_SIZE_4K as u64,
            blocks: 0,
            rdev,
            atime: Duration::default(),
            mtime: Duration::default(),
            ctime: Duration::default(),
        };
        let content = match node_type {
            NodeType::Directory => NodeContent::Dir(DirContent::default()),
            _ => NodeContent::File(FileContent::default()),
        };
        let result = Arc::new(Self {
            ino,
            metadata: Mutex::new(metadata),
            content,
            xattrs: Mutex::default(),
            user_data: NodeUserData::new(TypeMap::new()),
        });
        entry.insert(result.clone());
        drop(inodes);
        if let NodeContent::Dir(dir) = &result.content {
            let mut entries = dir.entries.lock();
            let _ = dir.insert(&mut entries, ".", InodeRef::new(fs.clone(), ino));
            let _ = dir.insert(
                &mut entries,
                "..",
                InodeRef::new(fs.clone(), parent.unwrap_or(ino)),
            );
        }
        result
    }

    fn as_file(&self) -> VfsResult<&FileContent> {
        match self.content {
            NodeContent::File(ref content) => Ok(content),
            _ => Err(VfsError::IsADirectory),
        }
    }

    fn as_dir(&self) -> VfsResult<&DirContent> {
        match self.content {
            NodeContent::Dir(ref content) => Ok(content),
            _ => Err(VfsError::NotADirectory),
        }
    }
}

struct InodeRef {
    fs: Arc<MemoryFs>,
    ino: u64,
}

impl InodeRef {
    pub fn new(fs: Arc<MemoryFs>, ino: u64) -> Self {
        fs.get(ino).metadata.lock().nlink += 1;
        Self { fs, ino }
    }

    fn get(&self) -> Arc<Inode> {
        self.fs.get(self.ino)
    }
}

impl Drop for InodeRef {
    fn drop(&mut self) {
        release_inode(&self.fs, &self.get(), 1);
    }
}

struct MemoryNode {
    fs: Arc<MemoryFs>,
    inode: Arc<Inode>,
    this: Option<WeakDirEntry>,
}

impl MemoryNode {
    pub fn new(fs: Arc<MemoryFs>, inode: Arc<Inode>, this: Option<WeakDirEntry>) -> Arc<Self> {
        Arc::new(Self { fs, inode, this })
    }

    fn new_entry(&self, name: &str, node_type: NodeType, inode: Arc<Inode>) -> VfsResult<DirEntry> {
        let fs = self.fs.clone();
        let reference = Reference::new(
            self.this.as_ref().and_then(WeakDirEntry::upgrade),
            name.to_owned(),
        );
        Ok(if node_type == NodeType::Directory {
            DirEntry::new_dir(
                |this| DirNode::new(MemoryNode::new(fs, inode, Some(this))),
                reference,
            )
        } else {
            DirEntry::new_file(
                FileNode::new(MemoryNode::new(fs, inode, None)),
                node_type,
                reference,
            )
        })
    }

    fn create_inner(
        &self,
        name: &str,
        node_type: NodeType,
        permission: NodePermission,
        rdev: DeviceId,
    ) -> VfsResult<DirEntry> {
        let dir = self.inode.as_dir()?;
        let mut entries = dir.entries.lock();

        if entries.is_empty() {
            return Err(VfsError::NotFound);
        }
        if entries.contains_key(name) {
            return Err(VfsError::AlreadyExists);
        }
        let inode = Inode::new(&self.fs, Some(self.inode.ino), node_type, permission, rdev);
        let _ = dir.insert(
            &mut entries,
            name,
            InodeRef::new(self.fs.clone(), inode.ino),
        );
        self.new_entry(name, node_type, inode)
    }
}

impl NodeOps for MemoryNode {
    fn inode(&self) -> u64 {
        self.inode.ino
    }

    fn metadata(&self) -> VfsResult<Metadata> {
        let mut metadata = self.inode.metadata.lock().clone();
        match &self.inode.content {
            NodeContent::File(content) => {
                metadata.size = *content.length.lock();
            }
            NodeContent::Dir(dir) => {
                metadata.size = dir.entries.lock().len() as u64;
            }
        }
        Ok(metadata)
    }

    fn update_metadata(&self, update: MetadataUpdate) -> VfsResult<()> {
        let mut metadata = self.inode.metadata.lock();
        if let Some(mode) = update.mode {
            metadata.mode = mode;
        }
        if let Some((uid, gid)) = update.owner {
            metadata.uid = uid;
            metadata.gid = gid;
        }
        if let Some(atime) = update.atime {
            metadata.atime = atime;
        }
        if let Some(mtime) = update.mtime {
            metadata.mtime = mtime;
        }
        Ok(())
    }

    fn filesystem(&self) -> &dyn FilesystemOps {
        self.fs.as_ref()
    }

    fn sync(&self, _data_only: bool) -> VfsResult<()> {
        Ok(())
    }

    fn into_any(self: Arc<Self>) -> Arc<dyn Any + Send + Sync> {
        self
    }

    fn flags(&self) -> NodeFlags {
        NodeFlags::ALWAYS_CACHE
    }

    fn shared_user_data(&self) -> Option<&NodeUserData> {
        Some(&self.inode.user_data)
    }

    fn get_xattr(&self, name: &str) -> VfsResult<Vec<u8>> {
        self.inode
            .xattrs
            .lock()
            .get(name)
            .cloned()
            .ok_or_else(|| VfsError::from(axerrno::LinuxError::ENODATA))
    }

    fn list_xattrs(&self) -> VfsResult<Vec<String>> {
        Ok(self.inode.xattrs.lock().keys().cloned().collect())
    }

    fn set_xattr(&self, name: &str, value: &[u8], flags: u32) -> VfsResult<()> {
        let mut xattrs = self.inode.xattrs.lock();
        let exists = xattrs.contains_key(name);
        if flags & XATTR_REPLACE != 0 && !exists {
            return Err(VfsError::from(axerrno::LinuxError::ENODATA));
        }
        if flags & XATTR_CREATE != 0 && exists {
            return Err(VfsError::AlreadyExists);
        }
        xattrs.insert(name.to_owned(), value.to_vec());
        Ok(())
    }

    fn remove_xattr(&self, name: &str) -> VfsResult<()> {
        self.inode
            .xattrs
            .lock()
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| VfsError::from(axerrno::LinuxError::ENODATA))
    }
}

impl FileNodeOps for MemoryNode {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> VfsResult<usize> {
        let file = self.inode.as_file()?;
        if let Some(symlink) = file.symlink.lock().as_ref() {
            assert_eq!(offset, 0);
            let len = buf.len().min(symlink.len());
            buf[..len].copy_from_slice(&symlink.as_bytes()[..len]);
            return Ok(len);
        }
        unreachable!("page cache should handle reading");
    }

    fn write_at(&self, _buf: &[u8], _offset: u64) -> VfsResult<usize> {
        unreachable!("page cache should handle writing");
    }

    fn append(&self, _buf: &[u8]) -> VfsResult<(usize, u64)> {
        unreachable!("page cache should handle writing");
    }

    fn set_len(&self, len: u64) -> VfsResult<()> {
        *self.inode.as_file()?.length.lock() = len;
        Ok(())
    }

    fn set_symlink(&self, target: &str) -> VfsResult<()> {
        let file = self.inode.as_file()?;
        *file.length.lock() = target.len() as u64;
        *file.symlink.lock() = Some(target.to_owned());
        Ok(())
    }
}
impl Pollable for MemoryNode {
    fn poll(&self) -> IoEvents {
        IoEvents::IN | IoEvents::OUT
    }

    fn register(&self, _context: &mut Context<'_>, _events: IoEvents) {}
}

impl DirNodeOps for MemoryNode {
    fn read_dir(&self, offset: u64, sink: &mut dyn DirEntrySink) -> VfsResult<usize> {
        let entries = self.inode.as_dir()?.entries.lock();
        if entries.is_empty() {
            return Err(VfsError::NotFound);
        }
        let mut ordered: Vec<_> = entries.iter().collect();
        ordered.sort_unstable_by_key(|(_, entry)| entry.id);
        let mut count = 0;
        for (name, entry) in ordered {
            if entry.id < offset {
                continue;
            }
            if !sink.accept(
                &name.0,
                entry.inode.ino,
                entry.inode.get().metadata.lock().node_type,
                entry.id.saturating_add(1),
            ) {
                return Ok(count);
            }
            count += 1;
        }
        Ok(count)
    }

    fn lookup(&self, name: &str) -> VfsResult<DirEntry> {
        let dir = self.inode.as_dir()?;
        let entries = dir.entries.lock();

        let entry = entries.get(name).ok_or(VfsError::NotFound)?;
        let inode = entry.inode.get();
        let node_type = inode.metadata.lock().node_type;
        self.new_entry(name, node_type, inode)
    }

    fn create(
        &self,
        name: &str,
        node_type: NodeType,
        permission: NodePermission,
    ) -> VfsResult<DirEntry> {
        self.create_inner(name, node_type, permission, DeviceId::default())
    }

    fn create_with_rdev(
        &self,
        name: &str,
        node_type: NodeType,
        permission: NodePermission,
        rdev: DeviceId,
    ) -> VfsResult<DirEntry> {
        self.create_inner(name, node_type, permission, rdev)
    }

    fn link(&self, name: &str, target: &DirEntry) -> VfsResult<DirEntry> {
        let dir = self.inode.as_dir()?;
        let mut entries = dir.entries.lock();

        let target = target.downcast::<Self>()?;
        if entries.is_empty() {
            return Err(VfsError::NotFound);
        }

        if entries.contains_key(name) {
            return Err(VfsError::AlreadyExists);
        }
        let inode = target.inode.clone();
        let node_type = target.metadata()?.node_type;
        let _ = dir.insert(
            &mut entries,
            name,
            InodeRef::new(self.fs.clone(), inode.ino),
        );
        self.new_entry(name, node_type, inode)
    }

    fn unlink(&self, name: &str) -> VfsResult<()> {
        let dir = self.inode.as_dir()?;
        let mut entries = dir.entries.lock();

        let Some(entry) = entries.get(name) else {
            return Err(VfsError::NotFound);
        };
        if let NodeContent::Dir(dir) = &entry.inode.get().content {
            let mut children = dir.entries.lock();
            if children.len() > 2 {
                return Err(VfsError::DirectoryNotEmpty);
            }
            // Dropping "." and ".." removes their links. Existing handles can
            // still stat the inode, but enumeration of this directory is dead.
            children.clear();
        }
        entries.remove(name);

        Ok(())
    }

    // TODO: atomicity
    fn rename(&self, src_name: &str, dst_dir: &DirNode, dst_name: &str) -> VfsResult<()> {
        let dst_node = dst_dir.downcast::<Self>()?;
        if let Ok(entry) = dst_dir.lookup(dst_name) {
            let src_entry = self.lookup(src_name)?;
            if entry.inode() == src_entry.inode() {
                return Ok(());
            }
        }

        let src_entry = self
            .inode
            .as_dir()?
            .entries
            .lock()
            .remove(src_name)
            .ok_or(VfsError::NotFound)?;
        if self.inode.ino != dst_node.inode.ino
            && let NodeContent::Dir(dir) = &src_entry.inode.get().content
        {
            dir.entries.lock().get_mut("..").unwrap().inode =
                InodeRef::new(self.fs.clone(), dst_node.inode.ino);
        }
        let dst = dst_node.inode.as_dir()?;
        let mut entries = dst.entries.lock();
        let replaced = dst.insert(&mut entries, dst_name, src_entry.inode);
        if let Some(replaced) = replaced
            && let NodeContent::Dir(dir) = &replaced.inode.get().content
        {
            dir.entries.lock().clear();
        }
        Ok(())
    }
}

impl Drop for MemoryNode {
    fn drop(&mut self) {
        release_inode(&self.fs, &self.inode, 0);
    }
}
