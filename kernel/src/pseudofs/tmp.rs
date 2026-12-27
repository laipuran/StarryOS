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

use axalloc::{UsageKind, global_allocator};
use axfs::CachedFile;
use axfs_ng_vfs::{
    DeviceId, DirEntry, DirEntrySink, DirNode, DirNodeOps, FileNode, FileNodeOps, Filesystem,
    FilesystemOps, Location, Metadata, MetadataUpdate, NodeFlags, NodeOps, NodePermission,
    NodeType, NodeUserData, PageCharge, Reference, StatFs, TypeMap, VfsError, VfsResult,
    WeakDirEntry, XATTR_CREATE, XATTR_REPLACE,
};
use axhal::mem::{phys_to_virt, virt_to_phys};
use axpoll::{IoEvents, Pollable};
use axsync::Mutex;
use hashbrown::HashMap;
use memory_addr::{PAGE_SIZE_4K, PhysAddr, VirtAddr};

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
    next_ino: AtomicU64,
    root: Mutex<Option<DirEntry>>,
    direct: bool,
}

impl MemoryFs {
    /// Creates a new empty memory filesystem.
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Filesystem {
        Self::with_limit(None)
    }

    pub fn with_limit(bytes: Option<u64>) -> Filesystem {
        Self::with_limit_mode(bytes, false)
    }

    pub fn with_limit_direct(bytes: Option<u64>) -> Filesystem {
        Self::with_limit_mode(bytes, true)
    }

    fn with_limit_mode(bytes: Option<u64>, direct: bool) -> Filesystem {
        let fs = Arc::new(Self {
            capacity: bytes.filter(|&n| n != 0).map(|n| {
                let pages = n.div_ceil(PAGE_SIZE_4K as u64);
                (pages, Arc::new(AtomicU64::new(pages)))
            }),
            next_ino: AtomicU64::new(1),
            root: Mutex::default(),
            direct,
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

#[derive(Default)]
struct FileContent {
    /// The length of the file content.
    ///
    /// We only need to store the length here because we delegate the actual
    /// content management to page cache.
    length: Mutex<u64>,
    symlink: Mutex<Option<String>>,
    /// Direct small-file frame storage used by direct-mode tmpfs instances.
    pages: Mutex<Vec<Option<Arc<Frame>>>>,
    /// Promoted page-cache handle once a direct file is mapped shared.
    promoted: Mutex<Option<CachedFile>>,
}

struct Frame {
    paddr: PhysAddr,
    _charge: Option<PageCharge>,
}

impl Frame {
    fn new(charge: Option<PageCharge>) -> Result<Self, VfsError> {
        let vaddr = VirtAddr::from(
            global_allocator()
                .alloc_pages(1, PAGE_SIZE_4K, UsageKind::PageCache)
                .map_err(|_| VfsError::NoMemory)?,
        );
        unsafe {
            core::ptr::write_bytes(vaddr.as_mut_ptr(), 0, PAGE_SIZE_4K);
        }
        Ok(Self {
            paddr: virt_to_phys(vaddr),
            _charge: charge,
        })
    }

    #[inline]
    fn data_ptr(&self) -> *mut u8 {
        phys_to_virt(self.paddr).as_mut_ptr()
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        let vaddr = phys_to_virt(self.paddr);
        global_allocator().dealloc_pages(vaddr.as_usize(), 1, UsageKind::PageCache);
    }
}

#[inline]
fn bytes_all_zero(buf: &[u8]) -> bool {
    unsafe { crate::memops::mem_is_zero(buf.as_ptr(), buf.len()) != 0 }
}

#[derive(Default)]
struct DirContent {
    entries: Mutex<HashMap<FileName, DirEntryRef>>,
    next_id: AtomicU64,
}

struct DirEntryRef {
    cached: Option<DirEntry>,
    inode: InodeRef,
    id: u64,
    is_dir: bool,
    node_type: NodeType,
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
        parent: Option<Arc<Inode>>,
        node_type: NodeType,
        permission: NodePermission,
        rdev: DeviceId,
    ) -> Arc<Inode> {
        let ino = fs.next_ino.fetch_add(1, AtomicOrdering::Relaxed);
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
        if let NodeContent::Dir(dir) = &result.content {
            let mut entries = dir.entries.lock();
            for (name, inode) in [
                (".", InodeRef::new(result.clone())),
                (
                    "..",
                    parent
                        .map(InodeRef::new)
                        .unwrap_or_else(|| InodeRef::new(result.clone())),
                ),
            ] {
                let id = dir.next_id.fetch_add(1, AtomicOrdering::Relaxed);
                entries.insert(
                    FileName::from(name),
                    DirEntryRef {
                        cached: None,
                        inode,
                        id,
                        is_dir: true,
                        node_type: NodeType::Directory,
                    },
                );
            }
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

struct InodeRef(Arc<Inode>);

impl InodeRef {
    pub fn new(inode: Arc<Inode>) -> Self {
        inode.metadata.lock().nlink += 1;
        Self(inode)
    }

    fn get(&self) -> Arc<Inode> {
        self.0.clone()
    }

    fn ino(&self) -> u64 {
        self.0.ino
    }
}

impl Drop for InodeRef {
    fn drop(&mut self) {
        let mut metadata = self.0.metadata.lock();
        metadata.nlink = metadata.nlink.saturating_sub(1);
    }
}

pub(crate) struct MemoryNode {
    fs: Arc<MemoryFs>,
    inode: Arc<Inode>,
    this: Option<WeakDirEntry>,
}

impl MemoryNode {
    fn new(fs: Arc<MemoryFs>, inode: Arc<Inode>, this: Option<WeakDirEntry>) -> Arc<Self> {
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
        let key = FileName::from(name);
        if entries.contains_key(&key) {
            return Err(VfsError::AlreadyExists);
        }
        let inode = Inode::new(
            &self.fs,
            Some(self.inode.clone()),
            node_type,
            permission,
            rdev,
        );
        let entry = self.new_entry(name, node_type, inode.clone())?;
        let cached = if !self.fs.direct || node_type == NodeType::Directory {
            Some(entry.clone())
        } else {
            None
        };
        let id = dir.next_id.fetch_add(1, AtomicOrdering::Relaxed);
        entries.insert(
            key,
            DirEntryRef {
                cached,
                inode: InodeRef::new(inode),
                id,
                is_dir: node_type == NodeType::Directory,
                node_type,
            },
        );
        Ok(entry)
    }

    /// Removes a leaf entry for the kernel's tmpfs fast path without going
    /// through the generic directory-cache layer (which this filesystem does
    /// not use; its own map is the dentry cache).
    pub(crate) fn fast_unlink(&self, name: &str, is_dir: bool) -> VfsResult<()> {
        if name == "." || name == ".." {
            return Err(VfsError::InvalidInput);
        }
        if name.len() > axfs_ng_vfs::path::MAX_NAME_LEN {
            return Err(VfsError::NameTooLong);
        }
        let dir = self.inode.as_dir()?;
        let mut entries = dir.entries.lock();
        let Some(entry) = entries.remove(name) else {
            return Err(VfsError::NotFound);
        };
        if entry.is_dir != is_dir {
            entries.insert(FileName::from(name), entry);
            return Err(if is_dir {
                VfsError::NotADirectory
            } else {
                VfsError::IsADirectory
            });
        }
        let topology = is_dir || entry.node_type == NodeType::Symlink;
        if topology {
            axfs_ng_vfs::bump_namespace_generation();
        }
        if entry.is_dir {
            let inode = entry.inode.get();
            if let NodeContent::Dir(dir) = &inode.content {
                let mut children = dir.entries.lock();
                if children.len() > 2 {
                    entries.insert(FileName::from(name), entry);
                    if topology {
                        axfs_ng_vfs::bump_namespace_generation();
                    }
                    return Err(VfsError::DirectoryNotEmpty);
                }
                children.clear();
            }
        }
        drop(entries);
        drop(entry);
        if topology {
            axfs_ng_vfs::bump_namespace_generation();
        }
        Ok(())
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
        if self.fs.direct && !matches!(self.inode.content, NodeContent::Dir(_)) {
            NodeFlags::NON_CACHEABLE | NodeFlags::BLOCKING
        } else {
            NodeFlags::ALWAYS_CACHE
        }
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

impl MemoryNode {
    pub(crate) fn is_direct_fs(&self) -> bool {
        self.fs.direct
    }

    fn direct_frame(
        &self,
        file: &FileContent,
        pages: &mut Vec<Option<Arc<Frame>>>,
        index: usize,
        create: bool,
    ) -> VfsResult<Option<Arc<Frame>>> {
        if pages.len() <= index {
            if !create {
                return Ok(None);
            }
            pages.resize_with(index + 1, || None);
        }
        if let Some(frame) = &pages[index] {
            return Ok(Some(frame.clone()));
        }
        if !create {
            return Ok(None);
        }
        let charge = self.fs.reserve_page()?;
        let frame = Arc::new(Frame::new(charge)?);
        pages[index] = Some(frame.clone());
        let _ = file;
        Ok(Some(frame))
    }

    pub(crate) fn promote_to_cached(&self, location: &Location) -> VfsResult<CachedFile> {
        let file = self.inode.as_file()?;
        if let Some(cache) = file.promoted.lock().clone() {
            return Ok(cache);
        }
        let cache = CachedFile::get_or_create(location.clone());
        let len = *file.length.lock();
        let pages = file.pages.lock().clone();
        let mut offset = 0u64;
        while offset < len {
            let index = (offset / PAGE_SIZE_4K as u64) as usize;
            let page_off = (offset % PAGE_SIZE_4K as u64) as usize;
            let count = (PAGE_SIZE_4K - page_off).min((len - offset) as usize);
            let slice = if let Some(Some(frame)) = pages.get(index) {
                unsafe { core::slice::from_raw_parts(frame.data_ptr().add(page_off), count) }
            } else {
                &[]
            };
            if !slice.is_empty() {
                cache.write_at(slice, offset)?;
            }
            offset += count as u64;
        }
        *file.promoted.lock() = Some(cache.clone());
        file.pages.lock().clear();
        Ok(cache)
    }

    fn direct_read_at(&self, file: &FileContent, buf: &mut [u8], offset: u64) -> VfsResult<usize> {
        let len = *file.length.lock();
        if offset >= len {
            return Ok(0);
        }
        let count = buf.len().min((len - offset) as usize);
        let pages = file.pages.lock();
        let mut done = 0usize;
        while done < count {
            let pos = offset + done as u64;
            let index = (pos / PAGE_SIZE_4K as u64) as usize;
            let page_off = (pos % PAGE_SIZE_4K as u64) as usize;
            let chunk = (PAGE_SIZE_4K - page_off).min(count - done);
            let dst = &mut buf[done..done + chunk];
            match pages.get(index).and_then(Option::as_ref) {
                Some(frame) => unsafe {
                    core::ptr::copy_nonoverlapping(
                        frame.data_ptr().add(page_off),
                        dst.as_mut_ptr(),
                        chunk,
                    );
                },
                None => dst.fill(0),
            }
            done += chunk;
        }
        Ok(done)
    }

    fn direct_write_at(&self, file: &FileContent, buf: &[u8], offset: u64) -> VfsResult<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let all_zero = bytes_all_zero(buf);
        let mut pages = file.pages.lock();
        let mut done = 0usize;
        while done < buf.len() {
            let pos = offset + done as u64;
            let index = (pos / PAGE_SIZE_4K as u64) as usize;
            let page_off = (pos % PAGE_SIZE_4K as u64) as usize;
            let chunk = (PAGE_SIZE_4K - page_off).min(buf.len() - done);
            if all_zero {
                if let Some(Some(frame)) = pages.get(index) {
                    unsafe {
                        core::ptr::write_bytes(frame.data_ptr().add(page_off), 0, chunk);
                    }
                }
                done += chunk;
                continue;
            }
            if pages.get(index).and_then(Option::as_ref).is_none() {
                self.direct_frame(file, &mut pages, index, true)?
                    .ok_or(VfsError::NoMemory)?;
            }
            let frame = pages[index].as_ref().unwrap();
            unsafe {
                core::ptr::copy_nonoverlapping(
                    buf.as_ptr().add(done),
                    frame.data_ptr().add(page_off),
                    chunk,
                );
            }
            done += chunk;
        }
        drop(pages);
        let mut length = file.length.lock();
        let end = offset.saturating_add(done as u64);
        if end > *length {
            *length = end;
        }
        Ok(done)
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
        if let Some(cache) = file.promoted.lock().clone() {
            return cache.read_at(buf, offset);
        }
        if self.fs.direct {
            return self.direct_read_at(file, buf, offset);
        }
        unreachable!("page cache should handle reading");
    }

    fn write_at(&self, buf: &[u8], offset: u64) -> VfsResult<usize> {
        let file = self.inode.as_file()?;
        if let Some(cache) = file.promoted.lock().clone() {
            return cache.write_at(buf, offset);
        }
        if self.fs.direct {
            return self.direct_write_at(file, buf, offset);
        }
        unreachable!("page cache should handle writing");
    }

    fn append(&self, buf: &[u8]) -> VfsResult<(usize, u64)> {
        let file = self.inode.as_file()?;
        let offset = *file.length.lock();
        if let Some(cache) = file.promoted.lock().clone() {
            return cache.append(buf);
        }
        if self.fs.direct {
            let n = self.direct_write_at(file, buf, offset)?;
            return Ok((n, offset + n as u64));
        }
        unreachable!("page cache should handle writing");
    }

    fn set_len(&self, len: u64) -> VfsResult<()> {
        let file = self.inode.as_file()?;
        let old_len = {
            let mut length = file.length.lock();
            let old = *length;
            *length = len;
            old
        };
        if self.fs.direct {
            if len < old_len
                && let Some(cache) = file.promoted.lock().clone()
            {
                cache.truncate_cached_pages(len)?;
            }
            let keep = len.div_ceil(PAGE_SIZE_4K as u64) as usize;
            let mut pages = file.pages.lock();
            if pages.len() > keep {
                pages.truncate(keep);
                if (len % PAGE_SIZE_4K as u64) != 0
                    && let Some(Some(frame)) = pages.last()
                {
                    let off = (len % PAGE_SIZE_4K as u64) as usize;
                    unsafe {
                        core::ptr::write_bytes(frame.data_ptr().add(off), 0, PAGE_SIZE_4K - off);
                    }
                }
            }
        }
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
    fn is_cacheable(&self) -> bool {
        false
    }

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
                entry.inode.ino(),
                entry.node_type,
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
        if let Some(cached) = &entry.cached {
            return Ok(cached.clone());
        }
        let inode = entry.inode.get();
        let node_type = entry.node_type;
        drop(entries);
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
        let entry = self.new_entry(name, node_type, inode.clone())?;
        let cached = if !self.fs.direct || node_type == NodeType::Directory {
            Some(entry.clone())
        } else {
            None
        };
        let id = dir.next_id.fetch_add(1, AtomicOrdering::Relaxed);
        entries.insert(
            FileName::from(name),
            DirEntryRef {
                cached,
                inode: InodeRef::new(inode),
                id,
                is_dir: node_type == NodeType::Directory,
                node_type,
            },
        );
        Ok(entry)
    }

    fn unlink(&self, name: &str) -> VfsResult<()> {
        let dir = self.inode.as_dir()?;
        let mut entries = dir.entries.lock();

        let Some(entry) = entries.remove(name) else {
            return Err(VfsError::NotFound);
        };
        if entry.is_dir {
            let inode = entry.inode.get();
            if let NodeContent::Dir(dir) = &inode.content {
                let mut children = dir.entries.lock();
                if children.len() > 2 {
                    entries.insert(FileName::from(name), entry);
                    return Err(VfsError::DirectoryNotEmpty);
                }
                // Dropping "." and ".." removes their links. Existing handles can
                // still stat the inode, but enumeration of this directory is dead.
                children.clear();
            }
        }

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
        let src_inode = src_entry.inode.get();
        if self.inode.ino != dst_node.inode.ino
            && let NodeContent::Dir(dir) = &src_inode.content
        {
            dir.entries.lock().get_mut("..").unwrap().inode = InodeRef::new(dst_node.inode.clone());
        }
        let moved_entry = dst_node.new_entry(dst_name, src_entry.node_type, src_inode)?;
        let moved_cached = if !self.fs.direct || src_entry.is_dir {
            Some(moved_entry)
        } else {
            None
        };
        let dst = dst_node.inode.as_dir()?;
        let mut entries = dst.entries.lock();
        if let Some(replaced) = entries.remove(dst_name)
            && replaced.is_dir
            && let NodeContent::Dir(dir) = &replaced.inode.get().content
        {
            dir.entries.lock().clear();
        }
        let id = dst.next_id.fetch_add(1, AtomicOrdering::Relaxed);
        entries.insert(
            FileName::from(dst_name),
            DirEntryRef {
                cached: moved_cached,
                inode: src_entry.inode,
                id,
                is_dir: src_entry.is_dir,
                node_type: src_entry.node_type,
            },
        );
        Ok(())
    }
}
