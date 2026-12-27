// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
use alloc::{
    boxed::Box,
    collections::BTreeMap,
    sync::{Arc, Weak},
    vec::Vec,
};
use core::{
    ops::{Bound, Range},
    sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering},
    task::Context,
};

use axalloc::{UsageKind, global_allocator};
use axfs_ng_vfs::{
    FileLengthCache, FileNode, Location, NodeFlags, NodePermission, NodeType, VfsError, VfsResult,
    path::Path,
};
use axhal::mem::{PhysAddr, VirtAddr, virt_to_phys};
use axio::{SeekFrom, prelude::*};
use axpoll::{IoEvents, Pollable};
use axsync::{Mutex, MutexGuard};
use intrusive_collections::{LinkedList, LinkedListAtomicLink, intrusive_adapter};
use lru::LruCache;
use spin::{Mutex as SpinMutex, RwLock};

use super::FsContext;

bitflags::bitflags! {
    /// Flags describing the access mode of an opened file.
    #[derive(Debug, Clone, Copy)]
    pub struct FileFlags: u8 {
        /// Read access.
        const READ = 1;
        /// Write access.
        const WRITE = 2;
        /// Execute access.
        const EXECUTE = 4;
        /// Append mode — writes always go to the end of the file.
        const APPEND = 8;
        /// Path-only handle, no actual I/O is permitted.
        const PATH = 16;
    }
}

/// Results returned by [`OpenOptions::open`].
pub enum OpenResult {
    /// The opened path is a regular file.
    File(File),
    /// The opened path is a directory.
    Dir(Location),
}

impl OpenResult {
    /// Converts into a [`File`], returning an error if this is a directory.
    pub fn into_file(self) -> VfsResult<File> {
        match self {
            Self::File(file) => Ok(file),
            Self::Dir(_) => Err(VfsError::IsADirectory),
        }
    }

    /// Converts into a [`Location`], returning an error if this is a file.
    pub fn into_dir(self) -> VfsResult<Location> {
        match self {
            Self::Dir(dir) => Ok(dir),
            Self::File(_) => Err(VfsError::NotADirectory),
        }
    }

    /// Extracts the underlying [`Location`] regardless of variant.
    pub fn into_location(self) -> Location {
        match self {
            Self::File(file) => file.location().clone(),
            Self::Dir(dir) => dir,
        }
    }
}

/// Options and flags which can be used to configure how a file is opened.
#[derive(Debug, Clone)]
pub struct OpenOptions {
    // generic
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
    directory: bool,
    no_follow: bool,
    direct: bool,
    user: Option<(u32, u32)>,
    path: bool,
    node_type: NodeType,
    // system-specific
    mode: u32,
}

impl OpenOptions {
    /// Creates a blank new set of options ready for configuration.
    pub fn new() -> Self {
        Self {
            // generic
            read: false,
            write: false,
            append: false,
            truncate: false,
            create: false,
            create_new: false,
            directory: false,
            no_follow: false,
            direct: false,
            user: None,
            path: false,
            node_type: NodeType::RegularFile,
            // system-specific
            mode: 0o666,
        }
    }

    /// Sets the option for read access.
    pub fn read(&mut self, read: bool) -> &mut Self {
        self.read = read;
        self
    }

    /// Sets the option for write access.
    pub fn write(&mut self, write: bool) -> &mut Self {
        self.write = write;
        self
    }

    /// Sets the option for the append mode.
    pub fn append(&mut self, append: bool) -> &mut Self {
        self.append = append;
        self
    }

    /// Sets the option for truncating a previous file.
    pub fn truncate(&mut self, truncate: bool) -> &mut Self {
        self.truncate = truncate;
        self
    }

    /// Sets the option to create a new file, or open it if it already exists.
    pub fn create(&mut self, create: bool) -> &mut Self {
        self.create = create;
        self
    }

    /// Sets the option to create a new file, failing if it already exists.
    pub fn create_new(&mut self, create_new: bool) -> &mut Self {
        self.create_new = create_new;
        self
    }

    /// Sets the option to open directory instead.
    pub fn directory(&mut self, directory: bool) -> &mut Self {
        self.directory = directory;
        self
    }

    /// Sets the option to not follow symlinks.
    pub fn no_follow(&mut self, no_follow: bool) -> &mut Self {
        self.no_follow = no_follow;
        self
    }

    /// Sets the option to open the file with direct I/O.\
    pub fn direct(&mut self, direct: bool) -> &mut Self {
        self.direct = direct;
        self
    }

    /// Sets the user and group id to open the file with.
    pub fn user(&mut self, uid: u32, gid: u32) -> &mut Self {
        self.user = Some((uid, gid));
        self
    }

    /// Sets the option for path only access.
    pub fn path(&mut self, path: bool) -> &mut Self {
        self.path = path;
        self
    }

    /// Sets the node type for the file.
    ///
    /// This will only be used if the file is created.
    pub fn node_type(&mut self, node_type: NodeType) -> &mut Self {
        self.node_type = node_type;
        self
    }

    /// Sets the mode bits that a new file will be created with.
    pub fn mode(&mut self, mode: u32) -> &mut Self {
        self.mode = mode;
        self
    }

    fn _open(&self, loc: Location) -> VfsResult<OpenResult> {
        let flags = self.to_flags()?;

        if self.directory {
            if flags.contains(FileFlags::WRITE) {
                return Err(VfsError::IsADirectory);
            }
            loc.check_is_dir()?;
        }
        if self.truncate {
            // Truncating an already-empty regular file is a no-op; in
            // particular, creat() on a newly created file does not need to
            // build and tear down a cached file handle just to set len 0.
            let already_empty_regular =
                loc.node_type() == NodeType::RegularFile && loc.len() == Ok(0);
            if !already_empty_regular {
                if loc.filesystem().name() == "tmpfs"
                    || (loc.node_type() == NodeType::RegularFile
                        && !loc.flags().contains(NodeFlags::NON_CACHEABLE))
                {
                    CachedFile::get_or_create(loc.clone()).set_len(0)?;
                } else {
                    reopen_cache::note_change(&loc);
                    loc.entry().as_file()?.set_len(0)?;
                    reopen_cache::note_change(&loc);
                }
            }
        }

        Ok(if loc.is_dir() {
            OpenResult::Dir(loc)
        } else {
            // TODO(mivik): is this correct?
            let non_cacheable_type = matches!(
                loc.node_type(),
                NodeType::CharacterDevice | NodeType::Fifo | NodeType::Socket
            );

            let direct = non_cacheable_type
                || self.path
                || self.direct
                || loc.flags().contains(NodeFlags::NON_CACHEABLE);
            let backend = if !direct || loc.flags().contains(NodeFlags::ALWAYS_CACHE) {
                FileBackend::new_cached(loc)
            } else {
                FileBackend::new_direct(loc)
            };
            OpenResult::File(File::new(backend, flags))
        })
    }

    /// Opens a file at the given [`Location`] using these options.
    pub fn open_loc(&self, loc: Location) -> VfsResult<OpenResult> {
        if !self.is_valid() {
            return Err(VfsError::InvalidInput);
        }
        self._open(loc)
    }

    /// Opens a file at the given path relative to the provided [`FsContext`].
    pub fn open(&self, context: &FsContext, path: impl AsRef<Path>) -> VfsResult<OpenResult> {
        if !self.is_valid() {
            return Err(VfsError::InvalidInput);
        }

        let loc = match context.resolve_parent(path.as_ref()) {
            Ok((parent, name)) => {
                let mut loc = parent.open_file(
                    &name,
                    &axfs_ng_vfs::OpenOptions {
                        create: self.create,
                        create_new: self.create_new,
                        node_type: self.node_type,
                        permission: NodePermission::from_bits_truncate(self.mode as _),
                        user: self.user,
                    },
                )?;
                if !self.no_follow {
                    loc = context
                        .with_current_dir(parent)?
                        .try_resolve_symlink(loc, &mut 0)?;
                }
                loc
            }
            Err(VfsError::InvalidInput) => {
                // root directory
                context.root_dir().clone()
            }
            Err(err) => return Err(err),
        };
        self._open(loc)
    }

    /// Opens (or creates) an entry below an already-resolved parent
    /// directory, avoiding a second path walk.
    pub fn open_in(
        &self,
        context: &FsContext,
        parent: &Location,
        name: &str,
    ) -> VfsResult<OpenResult> {
        if !self.is_valid() {
            return Err(VfsError::InvalidInput);
        }
        let mut loc = parent.open_file(
            name,
            &axfs_ng_vfs::OpenOptions {
                create: self.create,
                create_new: self.create_new,
                node_type: self.node_type,
                permission: NodePermission::from_bits_truncate(self.mode as _),
                user: self.user,
            },
        )?;
        if !self.no_follow && loc.node_type() == NodeType::Symlink {
            loc = context
                .with_current_dir(parent.clone())?
                .try_resolve_symlink(loc, &mut 0)?;
        }
        self._open(loc)
    }

    pub(crate) fn to_flags(&self) -> VfsResult<FileFlags> {
        Ok(match (self.read, self.write, self.append) {
            (true, false, false) => FileFlags::READ,
            (false, true, false) => FileFlags::WRITE,
            (true, true, false) => FileFlags::READ | FileFlags::WRITE,
            (false, _, true) => FileFlags::WRITE | FileFlags::APPEND,
            (true, _, true) => FileFlags::READ | FileFlags::WRITE | FileFlags::APPEND,
            (false, false, false) => return Err(VfsError::InvalidInput),
        } | if self.path {
            FileFlags::PATH
        } else {
            FileFlags::empty()
        })
    }

    pub(crate) fn is_valid(&self) -> bool {
        if !self.read && !self.write && !self.append {
            return true;
        }
        match (self.write, self.append) {
            (true, false) => {}
            (false, false) => {
                if self.truncate || self.create || self.create_new {
                    return false;
                }
            }
            (_, true) => {
                if self.truncate && !self.create_new {
                    return false;
                }
            }
        }
        true
    }
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self::new()
    }
}

const PAGE_SIZE: usize = 4096;
const BASE_CACHE_PAGES: usize = 64;
const MAX_CACHE_PAGES: usize = 4 * 1024 * 1024 / PAGE_SIZE;
const CACHE_GROWTH_LIMIT: usize = 16 * 1024 * 1024;
// Tmpfs data has no backing store. Leave room for faults during process and mount cleanup.
const TMPFS_RESERVE_PAGES: usize = 8 * 1024 * 1024 / PAGE_SIZE;

/// A single page-sized cache entry backed by a physical page.
#[derive(Debug)]
pub struct PageCache {
    _charge: Option<axfs_ng_vfs::PageCharge>,
    addr: VirtAddr,
    dirty: bool,
}

impl PageCache {
    #[inline(always)]
    fn new(charge: Option<axfs_ng_vfs::PageCharge>, in_memory: bool) -> VfsResult<Self> {
        let reserve = if in_memory { TMPFS_RESERVE_PAGES } else { 0 };
        let addr = global_allocator()
            .alloc_pages_with_reserve(1, PAGE_SIZE, UsageKind::PageCache, reserve)
            .inspect_err(|err| {
                warn!("Failed to allocate page cache: {:?}", err);
            })?;
        Ok(Self {
            _charge: charge,
            addr: addr.into(),
            dirty: false,
        })
    }

    /// Returns the physical address of this page.
    pub fn paddr(&self) -> PhysAddr {
        virt_to_phys(self.addr)
    }

    /// Marks this page as dirty so it will be flushed on eviction.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Returns a mutable slice over the page data.
    #[inline(always)]
    pub fn data(&mut self) -> &mut [u8] {
        unsafe { core::slice::from_raw_parts_mut(self.addr.as_mut_ptr(), PAGE_SIZE) }
    }
}

impl Drop for PageCache {
    fn drop(&mut self) {
        if self.dirty {
            warn!("dirty page dropped without flushing");
        }
        global_allocator().dealloc_pages(self.addr.as_usize(), 1, UsageKind::PageCache);
    }
}

type EvictListenerFn = Box<dyn Fn(u32, &PageCache) + Send + Sync>;

struct EvictListener {
    listener: EvictListenerFn,
    link: LinkedListAtomicLink,
}

intrusive_adapter!(EvictListenerAdapter = Box<EvictListener>: EvictListener { link: LinkedListAtomicLink });

const PAGE_BLOCK_SHIFT: u32 = 3;
const PAGE_BLOCK_SIZE: usize = 1 << PAGE_BLOCK_SHIFT;
const PAGE_BLOCK_MASK: u32 = (PAGE_BLOCK_SIZE as u32) - 1;

struct PageBlock {
    pages: [Option<PageCache>; PAGE_BLOCK_SIZE],
    present: u64,
}

impl PageBlock {
    fn new() -> Self {
        Self {
            pages: core::array::from_fn(|_| None),
            present: 0,
        }
    }

    #[inline]
    fn first_from(&self, start: usize) -> Option<u32> {
        let mask = if start >= PAGE_BLOCK_SIZE {
            0
        } else {
            self.present & (u64::MAX << start)
        };
        (mask != 0).then(|| mask.trailing_zeros())
    }
}

/// Sparse block page table for a cached file.
///
/// Pages are addressed directly by page number inside fixed-size blocks. The
/// dense low range uses a direct-indexed vector (the common small/medium file
/// case) while high sparse page numbers stay in a `BTreeMap`. This avoids
/// per-page hash/LRU node allocations and keeps common lookups O(1).
const SMALL_BLOCKS: u32 = 64;

/// Raw pointer to a page slot protected by the enclosing `page_cache` mutex.
#[derive(Clone, Copy)]
struct HotPagePtr(*mut PageCache);
// SAFETY: only accessed while the owning `Mutex<PageCacheMap>` is locked.
unsafe impl Send for HotPagePtr {}
unsafe impl Sync for HotPagePtr {}

struct PageCacheMap {
    small: Vec<Option<Box<PageBlock>>>,
    blocks: BTreeMap<u32, Box<PageBlock>>,
    len: usize,
    evict_cursor: u32,
    /// Most recently accessed page; points into a live `PageBlock` slot and
    /// is invalidated by every removal/replacement/clear.
    hot_pn: u32,
    hot_page: Option<HotPagePtr>,
}

impl PageCacheMap {
    fn new() -> Self {
        Self {
            small: Vec::new(),
            blocks: BTreeMap::new(),
            len: 0,
            evict_cursor: 0,
            hot_pn: u32::MAX,
            hot_page: None,
        }
    }

    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    fn block(&self, block_key: u32) -> Option<&PageBlock> {
        if block_key < SMALL_BLOCKS {
            self.small
                .get(block_key as usize)
                .and_then(|block| block.as_deref())
        } else {
            self.blocks.get(&block_key).map(|block| &**block)
        }
    }

    #[inline(always)]
    fn block_mut(&mut self, block_key: u32) -> Option<&mut PageBlock> {
        if block_key < SMALL_BLOCKS {
            self.small
                .get_mut(block_key as usize)
                .and_then(|block| block.as_deref_mut())
        } else {
            self.blocks.get_mut(&block_key).map(|block| &mut **block)
        }
    }

    #[inline(always)]
    fn block_mut_or_insert(&mut self, block_key: u32) -> &mut PageBlock {
        if block_key < SMALL_BLOCKS {
            let index = block_key as usize;
            if self.small.len() <= index {
                self.small.resize_with(index + 1, || None);
            }
            self.small[index]
                .get_or_insert_with(|| Box::new(PageBlock::new()))
                .as_mut()
        } else {
            self.blocks
                .entry(block_key)
                .or_insert_with(|| Box::new(PageBlock::new()))
                .as_mut()
        }
    }

    #[inline(always)]
    fn contains(&self, pn: u32) -> bool {
        self.block(pn >> PAGE_BLOCK_SHIFT)
            .is_some_and(|block| block.present & (1u64 << (pn & PAGE_BLOCK_MASK)) != 0)
    }

    #[inline(always)]
    fn get_mut(&mut self, pn: u32) -> Option<&mut PageCache> {
        if pn == self.hot_pn
            && let Some(ptr) = self.hot_page
        {
            // SAFETY: `hot_page` points into a live slot of this map and is
            // cleared whenever that slot is removed, replaced or cleared.
            return Some(unsafe { &mut *ptr.0 });
        }
        let block = self.block_mut(pn >> PAGE_BLOCK_SHIFT)?;
        let page = block.pages[(pn & PAGE_BLOCK_MASK) as usize].as_mut()?;
        let ptr = HotPagePtr(page as *mut PageCache);
        self.hot_pn = pn;
        self.hot_page = Some(ptr);
        Some(unsafe { &mut *ptr.0 })
    }

    fn put(&mut self, pn: u32, page: PageCache) -> Option<PageCache> {
        let block_key = pn >> PAGE_BLOCK_SHIFT;
        let off = (pn & PAGE_BLOCK_MASK) as usize;
        let block = self.block_mut_or_insert(block_key);
        let old = block.pages[off].replace(page);
        if old.is_none() {
            block.present |= 1u64 << off;
            self.len += 1;
        }
        old
    }

    fn pop(&mut self, pn: u32) -> Option<PageCache> {
        if pn == self.hot_pn {
            self.hot_page = None;
        }
        let block_key = pn >> PAGE_BLOCK_SHIFT;
        let off = (pn & PAGE_BLOCK_MASK) as usize;
        let removed = {
            let block = self.block_mut(block_key)?;
            let old = block.pages[off].take();
            if old.is_some() {
                block.present &= !(1u64 << off);
            }
            old
        };
        if removed.is_some() {
            self.len -= 1;
            let empty = self
                .block(block_key)
                .is_some_and(|block| block.present == 0);
            if empty {
                if block_key < SMALL_BLOCKS {
                    self.small[block_key as usize] = None;
                    while matches!(self.small.last(), Some(None)) {
                        self.small.pop();
                    }
                } else {
                    self.blocks.remove(&block_key);
                }
            }
        }
        removed
    }

    fn get_or_insert_mut<F>(&mut self, pn: u32, f: F) -> &mut PageCache
    where
        F: FnOnce() -> PageCache,
    {
        let block_key = pn >> PAGE_BLOCK_SHIFT;
        let off = (pn & PAGE_BLOCK_MASK) as usize;
        let mut missing = false;
        let ptr = {
            let block = self.block_mut_or_insert(block_key);
            if block.pages[off].is_none() {
                block.pages[off] = Some(f());
                block.present |= 1u64 << off;
                missing = true;
            }
            HotPagePtr(block.pages[off].as_mut().unwrap() as *mut PageCache)
        };
        if missing {
            self.len += 1;
        }
        self.hot_pn = pn;
        self.hot_page = Some(ptr);
        // SAFETY: `ptr` points into the live block owned by this map.
        unsafe { &mut *ptr.0 }
    }

    fn keys(&self) -> impl Iterator<Item = u32> + '_ {
        self.small
            .iter()
            .enumerate()
            .filter_map(|(index, block)| block.as_ref().map(|block| (index as u32, block)))
            .chain(
                self.blocks
                    .iter()
                    .map(|(&block_key, block)| (block_key, block)),
            )
            .flat_map(|(block_key, block)| {
                let mut rest = block.present;
                core::iter::from_fn(move || {
                    if rest == 0 {
                        None
                    } else {
                        let off = rest.trailing_zeros();
                        rest &= rest - 1;
                        Some((block_key << PAGE_BLOCK_SHIFT) | off)
                    }
                })
            })
    }

    fn any_dirty(&self) -> bool {
        self.small
            .iter()
            .flatten()
            .chain(self.blocks.values())
            .any(|block| {
                block
                    .pages
                    .iter()
                    .any(|slot| slot.as_ref().is_some_and(|page| page.dirty))
            })
    }

    fn try_for_each_mut(
        &mut self,
        mut f: impl FnMut(u32, &mut PageCache) -> VfsResult<()>,
    ) -> VfsResult<()> {
        for (index, slot) in self.small.iter_mut().enumerate() {
            let Some(block) = slot.as_deref_mut() else {
                continue;
            };
            for (off, slot) in block.pages.iter_mut().enumerate() {
                if let Some(page) = slot {
                    f(((index as u32) << PAGE_BLOCK_SHIFT) | off as u32, page)?;
                }
            }
        }
        for (&block_key, block) in self.blocks.iter_mut() {
            for (off, slot) in block.pages.iter_mut().enumerate() {
                if let Some(page) = slot {
                    f((block_key << PAGE_BLOCK_SHIFT) | off as u32, page)?;
                }
            }
        }
        Ok(())
    }

    /// Returns the next cached page for approximate clock eviction.
    fn next_victim(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        let cursor_block = self.evict_cursor >> PAGE_BLOCK_SHIFT;
        let cursor_off = (self.evict_cursor & PAGE_BLOCK_MASK) as usize;
        let mut found = self
            .block(cursor_block)
            .and_then(|block| block.first_from(cursor_off))
            .map(|off| (cursor_block, off));
        if found.is_none() {
            if cursor_block < SMALL_BLOCKS {
                for block_key in cursor_block + 1..SMALL_BLOCKS {
                    if let Some(off) = self.block(block_key).and_then(|block| block.first_from(0)) {
                        found = Some((block_key, off));
                        break;
                    }
                }
                if found.is_none() {
                    for (&block_key, block) in self.blocks.iter() {
                        if let Some(off) = block.first_from(0) {
                            found = Some((block_key, off));
                            break;
                        }
                    }
                }
            } else {
                for (&block_key, block) in self
                    .blocks
                    .range((Bound::Excluded(cursor_block), Bound::Unbounded))
                {
                    if let Some(off) = block.first_from(0) {
                        found = Some((block_key, off));
                        break;
                    }
                }
            }
        }
        if found.is_none() {
            for block_key in 0..cursor_block.min(SMALL_BLOCKS) {
                if let Some(off) = self.block(block_key).and_then(|block| block.first_from(0)) {
                    found = Some((block_key, off));
                    break;
                }
            }
            if found.is_none() && cursor_block >= SMALL_BLOCKS {
                for (&block_key, block) in self.blocks.range(..cursor_block) {
                    if let Some(off) = block.first_from(0) {
                        found = Some((block_key, off));
                        break;
                    }
                }
            }
        }
        if found.is_none()
            && let Some(off) = self
                .block(cursor_block)
                .and_then(|block| block.first_from(0))
            && (off as usize) < cursor_off
        {
            found = Some((cursor_block, off));
        }
        let (block_key, off) = found?;
        let pn = (block_key << PAGE_BLOCK_SHIFT) | off;
        self.evict_cursor = pn.wrapping_add(1);
        Some(pn)
    }

    fn clear_discard(&mut self) {
        self.hot_pn = u32::MAX;
        self.hot_page = None;
        for block in self
            .small
            .iter_mut()
            .filter_map(|block| block.as_deref_mut())
            .chain(self.blocks.values_mut().map(|block| &mut **block))
        {
            for slot in block.pages.iter_mut() {
                if let Some(page) = slot {
                    page.dirty = false;
                }
            }
        }
        self.small.clear();
        self.blocks.clear();
        self.len = 0;
        self.evict_cursor = 0;
    }
}

struct CachedFileShared {
    page_cache: Mutex<PageCacheMap>,
    evict_listeners: Mutex<LinkedList<EvictListenerAdapter>>,
    /// Number of live `CachedFile` handles for disk-backed caches.
    handles: AtomicUsize,
    /// Shared filesystem length hint, when the backend provides one.
    length_cache: Option<Arc<FileLengthCache>>,
    /// A deferred logical length extension has not been materialized yet.
    len_dirty: AtomicBool,
}

impl CachedFileShared {
    fn new(length_cache: Option<Arc<FileLengthCache>>) -> Self {
        Self {
            page_cache: Mutex::new(PageCacheMap::new()),
            evict_listeners: Mutex::new(LinkedList::default()),
            handles: AtomicUsize::new(1),
            length_cache,
            len_dirty: AtomicBool::new(false),
        }
    }

    #[inline(always)]
    fn mark_len_deferred(&self) {
        self.len_dirty.store(true, Ordering::Release);
    }

    /// Materializes a deferred logical length extension once per extension.
    fn materialize_len(&self, file: &FileNode) -> VfsResult<()> {
        if !self.len_dirty.swap(false, Ordering::AcqRel) || !file.supports_deferred_len() {
            return Ok(());
        }
        let result = (|| {
            let len = file.len()?;
            file.set_len(len)
        })();
        if result.is_err() {
            self.len_dirty.store(true, Ordering::Release);
        }
        result
    }

    fn evict_page(&self, file: &FileNode, pn: u32, page: &mut PageCache) -> VfsResult<()> {
        for listener in self.evict_listeners.lock().iter() {
            (listener.listener)(pn, page);
        }
        if page.dirty {
            let page_start = pn as u64 * PAGE_SIZE as u64;
            let len = (file.len()?.saturating_sub(page_start)).min(PAGE_SIZE as u64) as usize;
            if len > 0 {
                write_page_fully(file, &page.data()[..len], page_start)?;
            }
            page.dirty = false;
        }
        Ok(())
    }
}

fn write_page_fully(file: &FileNode, data: &[u8], offset: u64) -> VfsResult<()> {
    let mut written = 0usize;
    while written < data.len() {
        let remaining = data.len() - written;
        let count = file.write_at(&data[written..], offset + written as u64)?;
        if count == 0 {
            return Err(VfsError::WriteZero);
        }
        if count > remaining {
            return Err(VfsError::InvalidData);
        }
        written += count;
    }
    Ok(())
}

/// Flushes all dirty cached pages, combining consecutive full pages into one
/// write so the filesystem sees a single contiguous range. Returns whether
/// the last written byte reached the logical end of file, in which case the
/// filesystem write already materialized the inode size.
fn flush_dirty_pages_in_place(file: &FileNode, cache: &mut PageCacheMap) -> VfsResult<bool> {
    if !cache.any_dirty() {
        return Ok(false);
    }
    let mut pages = Vec::new();
    cache.try_for_each_mut(|pn, page| {
        if page.dirty {
            pages.push(pn);
        }
        Ok(())
    })?;
    if pages.is_empty() {
        return Ok(false);
    }
    let file_len = file.len()?;
    let mut covers_eof = false;
    let mut i = 0;
    while i < pages.len() {
        let pn = pages[i];
        let page_start = pn as u64 * PAGE_SIZE as u64;
        let len = file_len.saturating_sub(page_start).min(PAGE_SIZE as u64) as usize;
        if len == 0 {
            if let Some(page) = cache.get_mut(pn) {
                page.dirty = false;
            }
            i += 1;
            continue;
        }

        // Gather the whole run of consecutive dirty pages and write exactly
        // the logical range covered by the run.
        let mut run_end = i + 1;
        while run_end < pages.len()
            && pages[run_end] == pages[run_end - 1] + 1
            && (pages[run_end] as u64) * (PAGE_SIZE as u64) < file_len
        {
            run_end += 1;
        }
        let last_pn = pages[run_end - 1];
        let last_start = last_pn as u64 * PAGE_SIZE as u64;
        let last_len = file_len.saturating_sub(last_start).min(PAGE_SIZE as u64) as usize;
        let run_count = run_end - i;

        if run_count == 1 {
            let page = cache.get_mut(pn).unwrap();
            write_page_fully(file, &page.data()[..len], page_start)?;
        } else {
            let write_len = (run_count - 1) * PAGE_SIZE + last_len;
            let mut buf = Vec::new();
            buf.try_reserve_exact(write_len)
                .map_err(|_| VfsError::NoMemory)?;
            buf.resize(write_len, 0);
            for (k, &p) in pages[i..run_end].iter().enumerate() {
                let copy_len = if p == last_pn { last_len } else { PAGE_SIZE };
                let page = cache.get_mut(p).unwrap();
                let start = k * PAGE_SIZE;
                buf[start..start + copy_len].copy_from_slice(&page.data()[..copy_len]);
            }
            write_page_fully(file, &buf, page_start)?;
        }
        if last_start + last_len as u64 >= file_len {
            covers_eof = true;
        }
        for &p in &pages[i..run_end] {
            if let Some(page) = cache.get_mut(p) {
                page.dirty = false;
            }
        }
        i = run_end;
    }
    Ok(covers_eof)
}

fn zero_cached_tail_page(cache: &mut PageCacheMap, old_len: u64, len: u64) {
    if len <= old_len {
        return;
    }
    let old_last_page = (old_len / PAGE_SIZE as u64) as u32;
    if let Some(page) = cache.get_mut(old_last_page) {
        let page_start = old_last_page as u64 * PAGE_SIZE as u64;
        let start = (old_len - page_start) as usize;
        let end = (len.min(page_start + PAGE_SIZE as u64) - page_start) as usize;
        if start < end {
            page.data()[start..end].fill(0);
        }
    }
}

fn zero_unwritten_extension(
    data: &mut [u8],
    page_start: u64,
    old_len: u64,
    offset: u64,
    end: u64,
    written: usize,
) {
    let page_end = page_start + PAGE_SIZE as u64;
    let ext_start = old_len.max(page_start);
    let ext_end = end.min(page_end);
    if ext_start >= ext_end {
        return;
    }
    let cover_start = offset.max(ext_start);
    let cover_end = (offset + written as u64).min(ext_end);
    let s = (ext_start - page_start) as usize;
    let e = (ext_end - page_start) as usize;
    if cover_start >= cover_end {
        data[s..e].fill(0);
    } else {
        let cs = (cover_start - page_start) as usize;
        let ce = (cover_end - page_start) as usize;
        if s < cs {
            data[s..cs].fill(0);
        }
        if ce < e {
            data[ce..e].fill(0);
        }
    }
}

#[inline(always)]
fn write_into_cached_page(
    buf: &mut impl Read,
    page: &mut PageCache,
    page_start: u64,
    page_offset: usize,
    count: usize,
    old_len: u64,
    offset: u64,
    end: u64,
) -> VfsResult<usize> {
    let extend = end > old_len;
    let read = match buf.read(unsafe {
        page.data()
            .get_unchecked_mut(page_offset..page_offset + count)
    }) {
        Ok(read) => read,
        Err(err) => {
            if extend {
                zero_unwritten_extension(page.data(), page_start, old_len, offset, end, 0);
                page.dirty = true;
            }
            return Err(err.into());
        }
    };
    if extend && !(offset <= old_len && offset.saturating_add(read as u64) >= end) {
        zero_unwritten_extension(page.data(), page_start, old_len, offset, end, read);
    }
    if read > 0 || extend {
        page.dirty = true;
    }
    Ok(read)
}

/// A file handle with a sparse block page cache for buffered I/O.
pub struct CachedFile {
    inner: Location,
    shared: Arc<CachedFileShared>,
    in_memory: bool,
    /// Only one thread can append to the file at a time, while multiple writers
    /// are permitted.
    append_lock: RwLock<()>,
}

impl Clone for CachedFile {
    fn clone(&self) -> Self {
        if !self.in_memory {
            self.shared.handles.fetch_add(1, Ordering::Relaxed);
        }
        Self {
            inner: self.inner.clone(),
            shared: self.shared.clone(),
            in_memory: self.in_memory,
            append_lock: RwLock::new(()),
        }
    }
}

enum DiskCacheState {
    Active(Weak<CachedFileShared>),
    /// Keep a cache alive after a failed writeback so retry can flush its
    /// dirty pages and logical length instead of silently dropping them.
    Retained(Arc<CachedFileShared>),
}

struct DiskFileData(Mutex<Option<DiskCacheState>>);

impl DiskFileData {
    fn new() -> Self {
        Self(Mutex::new(None))
    }

    fn upgrade(state: Option<&DiskCacheState>) -> Option<Arc<CachedFileShared>> {
        match state {
            Some(DiskCacheState::Active(shared)) => shared.upgrade(),
            Some(DiskCacheState::Retained(shared)) => Some(shared.clone()),
            None => None,
        }
    }
}

/// Runs `f` with the inode's node-user-data lock held while preemption is
/// disabled. `NodeUserData` is a plain `spin::Mutex`, so a task preempted
/// inside this critical section would leave later lockers spinning forever on
/// a uniprocessor.
#[inline]
fn with_user_data<R>(location: &Location, f: impl FnOnce(&mut axfs_ng_vfs::TypeMap) -> R) -> R {
    let preempt_lock = kspin::SpinNoPreempt::new(());
    let _preempt_guard = preempt_lock.lock();
    let mut guard = location.user_data();
    f(&mut guard)
}
impl CachedFile {
    /// Returns an existing cached file for `location`, or creates a new one.
    pub fn get_or_create(location: Location) -> Self {
        let in_memory = location.filesystem().name() == "tmpfs";
        let length_cache = location
            .entry()
            .as_file()
            .ok()
            .and_then(|file| file.length_cache());

        let shared = if in_memory {
            with_user_data(&location, |guard| {
                let length_cache = length_cache.clone();
                guard.get_or_insert_arc_with(|| {
                    Arc::new(CachedFileShared::new(length_cache))
                })
            })
        } else {
            let data = with_user_data(&location, |guard| {
                guard.get_or_insert_with(DiskFileData::new)
            });
            let mut slot = data.0.lock();
            let existing = DiskFileData::upgrade(slot.as_ref());
            if let Some(shared) = existing {
                shared.handles.fetch_add(1, Ordering::Relaxed);
                *slot = Some(DiskCacheState::Active(Arc::downgrade(&shared)));
                drop(slot);
                shared
            } else if let Some(shared) = reopen_cache::take(&location) {
                shared.handles.fetch_add(1, Ordering::Relaxed);
                *slot = Some(DiskCacheState::Active(Arc::downgrade(&shared)));
                drop(slot);
                shared
            } else {
                let shared = Arc::new(CachedFileShared::new(length_cache));
                *slot = Some(DiskCacheState::Active(Arc::downgrade(&shared)));
                drop(slot);
                shared
            }
        };

        Self {
            inner: location,
            shared,
            in_memory,
            append_lock: RwLock::new(()),
        }
    }

    /// Returns `true` if both handles refer to the same shared state.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.shared, &other.shared)
    }

    /// Returns a weak identity shared by all mappings of this file cache.
    pub fn shared_identity(&self) -> Weak<dyn Send + Sync> {
        let identity = Arc::downgrade(&self.shared);
        identity
    }

    /// Returns `true` if this file is backed by an in-memory filesystem (e.g. tmpfs).
    pub fn in_memory(&self) -> bool {
        self.in_memory
    }

    /// Registers a listener that is called when a page is evicted from cache.
    ///
    /// Returns a handle that can later be passed to
    /// [`remove_evict_listener`](Self::remove_evict_listener).
    pub fn add_evict_listener<F>(&self, listener: F) -> usize
    where
        F: Fn(u32, &PageCache) + Send + Sync + 'static,
    {
        let pointer = Box::new(EvictListener {
            listener: Box::new(listener),
            link: LinkedListAtomicLink::new(),
        });
        let handle = pointer.as_ref() as *const EvictListener as usize;
        self.shared.evict_listeners.lock().push_back(pointer);
        handle
    }

    /// # Safety
    /// The handle must be valid, that means:
    /// - It must be returned by a previous call to `add_evict_listener` on the same `CachedFile`.
    /// - It must not be removed by a previous call to `remove_evict_listener`.
    pub unsafe fn remove_evict_listener(&self, handle: usize) {
        let mut guard = self.shared.evict_listeners.lock();
        let mut cursor = unsafe { guard.cursor_mut_from_ptr(handle as *const EvictListener) };
        cursor.remove();
    }

    #[inline(never)]
    fn page_or_insert<'a>(
        &self,
        file: &FileNode,
        cache: &'a mut PageCacheMap,
        pn: u32,
        skip_read: bool,
        known_missing: bool,
        zero_new_page: bool,
    ) -> VfsResult<(&'a mut PageCache, Option<(u32, PageCache)>)> {
        if !known_missing && cache.contains(pn) {
            return Ok((cache.get_mut(pn).unwrap(), None));
        }
        let mut under_pressure = !self.in_memory
            && (global_allocator().usage(UsageKind::PageCache) >= CACHE_GROWTH_LIMIT
                || global_allocator().available_pages() < CACHE_GROWTH_LIMIT / PAGE_SIZE);
        if under_pressure {
            reopen_cache::reclaim_pressure();
            under_pressure = !self.in_memory
                && (global_allocator().usage(UsageKind::PageCache) >= CACHE_GROWTH_LIMIT
                    || global_allocator().available_pages() < CACHE_GROWTH_LIMIT / PAGE_SIZE);
        }
        let mut evicted = None;
        // Grow active files on demand. Keep the original eviction policy under
        // memory pressure and avoid reserving a large hash table for every open.
        if !self.in_memory
            && cache.len() >= BASE_CACHE_PAGES
            && (cache.len() >= MAX_CACHE_PAGES || under_pressure)
        {
            // Cache is full, flush and remove the next clock victim. On
            // writeback failure the page stays dirty in the cache for retry.
            if let Some(pn) = cache.next_victim() {
                {
                    let page = cache.get_mut(pn).unwrap();
                    self.shared.evict_page(file, pn, page)?;
                }
                if !cache.any_dirty() {
                    self.shared.materialize_len(file)?;
                }
                evicted = cache.pop(pn).map(|page| (pn, page));
            }
        }

        // Page not in cache, read it
        let charge = if self.in_memory {
            self.inner.filesystem().reserve_page()?
        } else {
            None
        };
        let mut page = PageCache::new(charge, self.in_memory)?;
        if self.in_memory {
            page.data().fill(0);
        } else if skip_read {
            if zero_new_page {
                // Entire page is past the old logical EOF; most paths keep it zeroed.
                page.data().fill(0);
            }
            // Write-extension fast paths zero only the bytes that become visible
            // (gaps/unwritten extension); uninitialized tail is never exposed.
        } else {
            let n = file.read_at(page.data(), pn as u64 * PAGE_SIZE as u64)?;
            page.data()[n..].fill(0);
        }
        let page = cache.get_or_insert_mut(pn, || page);
        Ok((page, evicted))
    }

    #[inline(always)]
    fn file_len(&self, file: &FileNode) -> VfsResult<u64> {
        if let Some(cache) = &self.shared.length_cache
            && let Some(len) = cache.cached_len()
        {
            return Ok(len);
        }
        file.len()
    }

    #[inline(always)]
    fn extend_file_len(&self, file: &FileNode, old_len: u64, new_len: u64) -> VfsResult<()> {
        if let Some(cache) = &self.shared.length_cache
            && cache.extend_deferred(old_len, new_len)
        {
            if cache.has_retired() {
                file.notify_retired_len_update();
            }
            if file.supports_deferred_len() {
                self.shared.mark_len_deferred();
            }
            return Ok(());
        }
        let result = file.set_len_deferred(new_len);
        if result.is_ok() && file.supports_deferred_len() {
            self.shared.mark_len_deferred();
        }
        result
    }

    /// Invokes `f` with the cached page at `pn`, or `None` if it is not cached.
    pub fn with_page<R>(&self, pn: u32, f: impl FnOnce(Option<&mut PageCache>) -> R) -> R {
        f(self.shared.page_cache.lock().get_mut(pn))
    }

    /// Invokes `f` with the cached page at `pn`, loading it from disk if absent.
    ///
    /// If loading the page causes an eviction, the evicted `(page_number, page)`
    /// pair is also passed to `f`.
    pub fn with_page_or_insert<R>(
        &self,
        pn: u32,
        f: impl FnOnce(&mut PageCache, Option<(u32, PageCache)>) -> VfsResult<R>,
    ) -> VfsResult<R> {
        let mut guard = self.shared.page_cache.lock();
        let file = self.inner.entry().as_file()?;
        let (page, evicted) = match guard.get_mut(pn) {
            Some(page) => (page, None),
            None => self.page_or_insert(file, &mut guard, pn, false, true, true)?,
        };
        if !self.in_memory {
            let page_start = pn as u64 * PAGE_SIZE as u64;
            let valid =
                (self.file_len(file)?.saturating_sub(page_start)).min(PAGE_SIZE as u64) as usize;
            if valid < PAGE_SIZE {
                // Do not expose unwritten/uninitialized tail through mmap.
                page.data()[valid..].fill(0);
            }
        }
        f(page, evicted)
    }

    /// Invokes `f` for cached pages in `start_page..end_page`, skipping absent
    /// pages without reading them from disk. Returns the number of pages for
    /// which `f` returned `Ok(true)`.
    ///
    /// Bytes beyond the logical end of a disk-backed file are cleared before
    /// the callback runs, matching [`Self::with_page_or_insert`].
    pub fn with_present_pages(
        &self,
        start_page: u32,
        end_page: u32,
        mut f: impl FnMut(u32, &mut PageCache) -> VfsResult<bool>,
    ) -> VfsResult<usize> {
        let mut guard = self.shared.page_cache.lock();
        let file_len = if self.in_memory {
            0
        } else {
            let file = self.inner.entry().as_file()?;
            self.file_len(file)?
        };
        let mut count = 0usize;
        for pn in start_page..end_page {
            let Some(page) = guard.get_mut(pn) else {
                continue;
            };
            if !self.in_memory {
                let page_start = pn as u64 * PAGE_SIZE as u64;
                let valid = (file_len.saturating_sub(page_start)).min(PAGE_SIZE as u64) as usize;
                if valid < PAGE_SIZE {
                    // Do not expose unwritten/uninitialized tail through mmap.
                    page.data()[valid..].fill(0);
                }
            }
            if f(pn, page)? {
                count += 1;
            }
        }
        Ok(count)
    }

    #[inline(never)]
    fn with_pages<T>(
        &self,
        range: Range<u64>,
        page_initial: impl FnOnce(&FileNode) -> VfsResult<(T, Option<u64>)>,
        mut page_each: impl FnMut(T, &mut PageCache, Range<usize>) -> VfsResult<T>,
    ) -> VfsResult<T> {
        let file = self.inner.entry().as_file()?;
        let (mut initial, old_len_for_missing) = page_initial(file)?;
        let start_page = (range.start / PAGE_SIZE as u64) as u32;
        let end_page = range.end.div_ceil(PAGE_SIZE as u64) as u32;
        let mut page_offset = (range.start % PAGE_SIZE as u64) as usize;
        for pn in start_page..end_page {
            let page_start = pn as u64 * PAGE_SIZE as u64;
            let skip_read = old_len_for_missing.is_some_and(|old_len| page_start >= old_len);

            let mut guard = self.shared.page_cache.lock();
            let page = match guard.get_mut(pn) {
                Some(page) => page,
                None => {
                    self.page_or_insert(file, &mut guard, pn, skip_read, true, true)?
                        .0
                }
            };

            initial = page_each(
                initial,
                page,
                page_offset..(range.end - page_start).min(PAGE_SIZE as u64) as usize,
            )?;
            page_offset = 0;
        }

        Ok(initial)
    }

    /// Reads data from the file at `offset` into `dst`.
    #[inline(always)]
    pub fn read_at(&self, mut dst: impl Write + IoBufMut, offset: u64) -> VfsResult<usize> {
        let len = if let Some(cache) = &self.shared.length_cache
            && let Some(len) = cache.cached_len()
        {
            len
        } else {
            self.inner.entry().as_file()?.len()?
        };
        let end = (offset + dst.remaining_mut() as u64).min(len);
        if end <= offset {
            return Ok(0);
        }
        if self.in_memory {
            return self.read_at_in_memory(dst, offset, end);
        }
        let start_page = offset / PAGE_SIZE as u64;
        if start_page == (end - 1) / PAGE_SIZE as u64
            && let Ok(page_key) = u32::try_from(start_page)
        {
            let page_offset = (offset % PAGE_SIZE as u64) as usize;
            let count = (end - offset) as usize;
            let mut guard = self.shared.page_cache.lock();
            if let Some(page) = guard.get_mut(page_key) {
                // Single-page branch guarantees the range stays in this page.
                let slice = unsafe { page.data().get_unchecked(page_offset..page_offset + count) };
                let read = dst.write(slice)?;
                return Ok(read);
            }
        }
        self.read_at_pages(self.inner.entry().as_file()?, dst, offset, end)
    }

    #[inline(never)]
    fn read_at_in_memory(
        &self,
        mut dst: impl Write + IoBufMut,
        offset: u64,
        end: u64,
    ) -> VfsResult<usize> {
        // Reading a hole must work even when the mount has no free pages.
        static ZERO: [u8; PAGE_SIZE] = [0; PAGE_SIZE];
        let mut pos = offset;
        while pos < end {
            let pn = (pos / PAGE_SIZE as u64) as u32;
            let start = pos as usize % PAGE_SIZE;
            let count = (PAGE_SIZE - start).min((end - pos) as usize);
            let n = self.with_page(pn, |page| {
                let data: &[u8] = match page {
                    Some(page) => page.data(),
                    None => &ZERO,
                };
                dst.write(&data[start..start + count])
            })?;
            pos += n as u64;
            if n < count {
                break;
            }
        }
        Ok((pos - offset) as usize)
    }

    #[inline(never)]
    fn read_at_pages(
        &self,
        file: &FileNode,
        mut dst: impl Write + IoBufMut,
        offset: u64,
        end: u64,
    ) -> VfsResult<usize> {
        let start_page = (offset / PAGE_SIZE as u64) as u32;
        let end_page = end.div_ceil(PAGE_SIZE as u64) as u32;
        let mut page_offset = (offset % PAGE_SIZE as u64) as usize;
        let mut total = 0usize;
        for pn in start_page..end_page {
            let page_start = pn as u64 * PAGE_SIZE as u64;
            let page_end = (end - page_start).min(PAGE_SIZE as u64) as usize;
            let mut guard = self.shared.page_cache.lock();
            let page = match guard.get_mut(pn) {
                Some(page) => page,
                None => {
                    self.page_or_insert(file, &mut guard, pn, false, true, true)?
                        .0
                }
            };
            let written = dst.write(&page.data()[page_offset..page_end])?;
            total += written;
            if written < page_end - page_offset {
                break;
            }
            page_offset = 0;
        }
        Ok(total)
    }

    /// Fast single-page read from a cached disk file.
    #[inline(always)]
    fn read_fast<F>(&self, offset: u64, requested: usize, copy: &mut F) -> VfsResult<Option<usize>>
    where
        F: FnMut(&[u8]) -> VfsResult<usize>,
    {
        if self.in_memory || requested == 0 {
            return Ok(None);
        }
        let Some(len) = self
            .shared
            .length_cache
            .as_ref()
            .and_then(|cache| cache.cached_len())
        else {
            return Ok(None);
        };
        let end = (offset + requested as u64).min(len);
        if end <= offset {
            return Ok(Some(0));
        }
        let start_page = offset / PAGE_SIZE as u64;
        if start_page != (end - 1) / PAGE_SIZE as u64 {
            return Ok(None);
        }
        let Ok(page_key) = u32::try_from(start_page) else {
            return Ok(None);
        };
        let page_offset = (offset % PAGE_SIZE as u64) as usize;
        let count = (end - offset) as usize;
        let mut guard = self.shared.page_cache.lock();
        let Some(page) = guard.get_mut(page_key) else {
            return Ok(None);
        };
        let data = unsafe { page.data().get_unchecked(page_offset..page_offset + count) };
        Ok(Some(copy(data)?))
    }

    /// Fast single-page write into a cached disk file (including EOF extension).
    #[inline(always)]
    fn write_fast<F>(&self, offset: u64, requested: usize, copy: &mut F) -> VfsResult<Option<usize>>
    where
        F: FnMut(&mut [u8]) -> VfsResult<usize>,
    {
        if self.in_memory || requested == 0 {
            return Ok(None);
        }
        let Some(len) = self
            .shared
            .length_cache
            .as_ref()
            .and_then(|cache| cache.cached_len())
        else {
            return Ok(None);
        };
        let end = offset + requested as u64;
        if end <= offset {
            return Ok(None);
        }
        let start_page = offset / PAGE_SIZE as u64;
        if start_page != (end - 1) / PAGE_SIZE as u64 {
            return Ok(None);
        }
        let Ok(page_key) = u32::try_from(start_page) else {
            return Ok(None);
        };
        let page_offset = (offset % PAGE_SIZE as u64) as usize;
        let count = (end - offset) as usize;

        if end <= len {
            let mut guard = self.shared.page_cache.lock();
            let Some(page) = guard.get_mut(page_key) else {
                return Ok(None);
            };
            let slice = unsafe {
                page.data()
                    .get_unchecked_mut(page_offset..page_offset + count)
            };
            let read = copy(slice)?;
            if read > 0 {
                page.dirty = true;
            }
            return Ok(Some(read));
        }

        let file = self.inner.entry().as_file()?;
        let mut guard = self.shared.page_cache.lock();
        self.extend_file_len(file, len, end)?;
        let old_last_page = (len / PAGE_SIZE as u64) as u32;
        if old_last_page != page_key {
            zero_cached_tail_page(&mut guard, len, end);
        }
        let page_start = page_key as u64 * PAGE_SIZE as u64;
        let page = match guard.get_mut(page_key) {
            Some(page) => page,
            None => {
                let skip_read = page_start >= len;
                self.page_or_insert(file, &mut guard, page_key, skip_read, true, false)?
                    .0
            }
        };
        let read = match copy(unsafe {
            page.data()
                .get_unchecked_mut(page_offset..page_offset + count)
        }) {
            Ok(read) => read,
            Err(err) => {
                zero_unwritten_extension(page.data(), page_start, len, offset, end, 0);
                page.dirty = true;
                return Err(err);
            }
        };
        if !(offset <= len && offset.saturating_add(read as u64) >= end) {
            zero_unwritten_extension(page.data(), page_start, len, offset, end, read);
        }
        if read > 0 || end > len {
            page.dirty = true;
        }
        Ok(Some(read))
    }

    #[inline(always)]
    fn write_at_locked(&self, buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        if self.in_memory {
            self.write_at_prefix_locked(buf, offset)
        } else {
            self.write_at_disk_locked(buf, offset)
        }
    }

    #[inline(always)]
    fn write_at_disk_locked(&self, mut buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        let end = offset + buf.remaining() as u64;
        let start_page = offset / PAGE_SIZE as u64;
        if end > offset
            && start_page == (end - 1) / PAGE_SIZE as u64
            && let Ok(page_key) = u32::try_from(start_page)
        {
            let page_offset = (offset % PAGE_SIZE as u64) as usize;
            let count = (end - offset) as usize;
            if let Some(len) = self
                .shared
                .length_cache
                .as_ref()
                .and_then(|cache| cache.cached_len())
            {
                let mut guard = self.shared.page_cache.lock();
                if end <= len
                    && let Some(page) = guard.get_mut(page_key)
                {
                    let slice = unsafe {
                        page.data()
                            .get_unchecked_mut(page_offset..page_offset + count)
                    };
                    let read = buf.read(slice)?;
                    if read > 0 {
                        page.dirty = true;
                    }
                    return Ok(read);
                }
                let file = self.inner.entry().as_file()?;
                return self.write_at_disk_extend(
                    buf,
                    offset,
                    end,
                    page_key,
                    page_offset,
                    start_page * PAGE_SIZE as u64,
                    count,
                    file,
                    len,
                    guard,
                );
            }
            let file = self.inner.entry().as_file()?;
            let mut guard = self.shared.page_cache.lock();
            let len = self.file_len(file)?;
            if end <= len
                && let Some(page) = guard.get_mut(page_key)
            {
                let slice = unsafe {
                    page.data()
                        .get_unchecked_mut(page_offset..page_offset + count)
                };
                let read = buf.read(slice)?;
                if read > 0 {
                    page.dirty = true;
                }
                return Ok(read);
            }
            return self.write_at_disk_extend(
                buf,
                offset,
                end,
                page_key,
                page_offset,
                start_page * PAGE_SIZE as u64,
                count,
                file,
                len,
                guard,
            );
        }
        self.write_at_disk_pages(buf, offset, end)
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn write_at_disk_extend(
        &self,
        mut buf: impl Read + IoBuf,
        offset: u64,
        end: u64,
        page_key: u32,
        page_offset: usize,
        page_start: u64,
        count: usize,
        file: &FileNode,
        len: u64,
        mut guard: MutexGuard<'_, PageCacheMap>,
    ) -> VfsResult<usize> {
        if end > len {
            self.extend_file_len(file, len, end)?;
            let old_last_page = (len / PAGE_SIZE as u64) as u32;
            if old_last_page != page_key {
                zero_cached_tail_page(&mut guard, len, end);
            }
        }
        let page = match guard.get_mut(page_key) {
            Some(page) => page,
            None => {
                let skip_read = page_start >= len;
                self.page_or_insert(file, &mut guard, page_key, skip_read, true, false)?
                    .0
            }
        };
        write_into_cached_page(
            &mut buf,
            page,
            page_start,
            page_offset,
            count,
            len,
            offset,
            end,
        )
    }

    #[inline(never)]
    fn write_at_disk_pages(
        &self,
        mut buf: impl Read + IoBuf,
        offset: u64,
        end: u64,
    ) -> VfsResult<usize> {
        self.with_pages(
            offset..end,
            |file| {
                // A sparse write can expose the cached tail of a truncated file.
                let mut cache = self.shared.page_cache.lock();
                let old_len = self.file_len(file)?;
                self.extend_len_locked(file, &mut cache, old_len, end)?;
                Ok((0, Some(old_len)))
            },
            |written, page, range| {
                let len = range.end - range.start;
                buf.read(unsafe { page.data().get_unchecked_mut(range.start..range.end) })?;
                if !self.in_memory {
                    page.dirty = true;
                }
                Ok(written + len)
            },
        )
    }

    /// Writes `buf` to the file at `offset`.
    #[inline(always)]
    pub fn write_at(&self, buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        let _guard = self.append_lock.read();
        self.write_at_locked(buf, offset)
    }

    /// Writes while the caller already serializes this handle's cursor with
    /// `append`/`write`, so the shared append lock is unnecessary.
    #[inline(always)]
    pub(crate) fn write_at_locked_unlocked(
        &self,
        buf: impl Read + IoBuf,
        offset: u64,
    ) -> VfsResult<usize> {
        self.write_at_locked(buf, offset)
    }

    #[inline(never)]
    fn extend_len_locked(
        &self,
        file: &FileNode,
        cache: &mut PageCacheMap,
        old_len: u64,
        len: u64,
    ) -> VfsResult<()> {
        if len <= old_len {
            return Ok(());
        }
        self.extend_file_len(file, old_len, len)?;
        zero_cached_tail_page(cache, old_len, len);
        Ok(())
    }

    #[inline(never)]
    fn write_at_prefix_locked(
        &self,
        mut src: impl Read + IoBuf,
        mut offset: u64,
    ) -> VfsResult<usize> {
        let file = self.inner.entry().as_file()?;
        let mut written = 0usize;
        let mut buf = [core::mem::MaybeUninit::<u8>::uninit(); PAGE_SIZE];

        while src.remaining() > 0 {
            let page_offset = (offset % PAGE_SIZE as u64) as usize;
            let requested = src.remaining().min(PAGE_SIZE - page_offset);
            // `Read` requires an initialized destination slice; only the bytes
            // requested for this chunk are ever touched.
            let dst = unsafe {
                core::ptr::write_bytes(buf.as_mut_ptr() as *mut u8, 0, requested);
                core::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, requested)
            };
            let read = match src.read(dst) {
                Ok(read) if read <= requested => read,
                Ok(_) => {
                    return if written > 0 {
                        Ok(written)
                    } else {
                        Err(VfsError::InvalidInput)
                    };
                }
                Err(error) => {
                    return if written > 0 {
                        Ok(written)
                    } else {
                        Err(error.into())
                    };
                }
            };
            if read == 0 {
                break;
            }

            let Some(end) = offset.checked_add(read as u64) else {
                return if written > 0 {
                    Ok(written)
                } else {
                    Err(VfsError::InvalidInput)
                };
            };
            let page_number = offset / PAGE_SIZE as u64;
            let Ok(page_number) = u32::try_from(page_number) else {
                return if written > 0 {
                    Ok(written)
                } else {
                    Err(VfsError::InvalidInput)
                };
            };
            let page_start = page_number as u64 * PAGE_SIZE as u64;

            let result = (|| {
                let mut cache = self.shared.page_cache.lock();
                let old_len = self.file_len(file)?;
                if end > old_len {
                    self.extend_file_len(file, old_len, end)?;
                    let old_last_page = (old_len / PAGE_SIZE as u64) as u32;
                    if old_last_page != page_number {
                        zero_cached_tail_page(&mut cache, old_len, end);
                    }
                }
                let page = match cache.get_mut(page_number) {
                    Some(page) => page,
                    None => {
                        let skip_read = page_start >= old_len;
                        self.page_or_insert(file, &mut cache, page_number, skip_read, true, false)?
                            .0
                    }
                };
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        buf.as_ptr() as *const u8,
                        page.data().as_mut_ptr().add(page_offset),
                        read,
                    );
                }
                if end > old_len && offset > old_len {
                    zero_unwritten_extension(page.data(), page_start, old_len, offset, end, read);
                }
                if !self.in_memory {
                    page.dirty = true;
                }
                Ok(())
            })();
            if let Err(error) = result {
                return if written > 0 { Ok(written) } else { Err(error) };
            }

            written += read;
            offset = end;
        }

        Ok(written)
    }

    /// Writes the readable prefix of `buf` to the file at `offset`.
    ///
    /// Unlike [`write_at`](Self::write_at), a read error after some bytes have
    /// been obtained returns the successfully written prefix.
    #[inline(always)]
    pub fn write_at_prefix(&self, buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        let _guard = self.append_lock.read();
        self.write_at_prefix_locked(buf, offset)
    }

    /// Appends `buf` to the end of the file. Returns `(bytes_written, new_end)`.
    pub fn append(&self, buf: impl Read + IoBuf) -> VfsResult<(usize, u64)> {
        let _guard = self.append_lock.write();
        let file = self.inner.entry().as_file()?;
        let len = self.file_len(file)?;
        self.write_at_locked(buf, len)
            .map(|written| (written, len + written as u64))
    }

    /// Reserve space on capacity-limited tmpfs mounts before extending the file.
    pub fn preallocate(&self, range: Range<u64>, keep_size: bool) -> VfsResult<()> {
        if !self.in_memory || range.is_empty() {
            return Err(VfsError::InvalidInput);
        }
        let size = PAGE_SIZE as u64;
        let last = u32::try_from((range.end - 1) / size).map_err(|_| VfsError::InvalidInput)?;
        let file = self.inner.entry().as_file()?;
        let mut cache = self.shared.page_cache.lock();
        let old_len = file.len()?;
        let mut added = Vec::new();
        let result = (|| {
            for pn in (range.start / size) as u32..=last {
                if !cache.contains(pn) {
                    // Unmetered tmpfs has no quota to reserve. Keep its sparse backing.
                    let Some(charge) = self.inner.filesystem().reserve_page()? else {
                        break;
                    };
                    added.try_reserve(1).map_err(|_| VfsError::NoMemory)?;
                    let mut page = PageCache::new(Some(charge), self.in_memory)?;
                    page.data().fill(0);
                    cache.put(pn, page);
                    added.push(pn);
                }
            }
            if keep_size {
                Ok(())
            } else {
                self.extend_len_locked(file, &mut cache, old_len, range.end)
            }
        })();
        if result.is_err() {
            // Existing pages, including reservations by earlier calls, must survive.
            for pn in added {
                cache.pop(pn);
            }
        }
        result
    }

    /// Release whole tmpfs pages and zero partial pages without changing file size.
    pub fn punch_hole(&self, range: Range<u64>) -> VfsResult<()> {
        if !self.in_memory || range.is_empty() {
            return Err(VfsError::InvalidInput);
        }
        let mut cache = self.shared.page_cache.lock();
        // Mapped pages cannot be freed until all address spaces have unmapped them.
        if !self.shared.evict_listeners.lock().is_empty() {
            return Err(VfsError::ResourceBusy);
        }
        let size = PAGE_SIZE as u64;
        let mut remove = Vec::new();
        for pn in cache.keys() {
            let start = u64::from(pn) * size;
            if range.start <= start && start + size <= range.end {
                remove.try_reserve(1).map_err(|_| VfsError::NoMemory)?;
                remove.push(pn);
            }
        }
        for pn in remove {
            cache.pop(pn);
        }
        for pn in [range.start / size, (range.end - 1) / size] {
            if let Ok(key) = u32::try_from(pn)
                && let Some(page) = cache.get_mut(key)
            {
                let start = range.start.saturating_sub(pn * size) as usize;
                let end = (range.end - pn * size).min(size) as usize;
                page.data()[start..end].fill(0);
            }
        }
        Ok(())
    }

    /// Truncates or extends the file to `len` bytes.
    pub fn set_len(&self, len: u64) -> VfsResult<()> {
        let result = self.set_len_inner(len);
        reopen_cache::note_change(&self.inner);
        result
    }

    /// Drops cached pages beyond `len` without changing the underlying inode
    /// length. Used when a direct-mode tmpfs file has been promoted for mmap.
    pub fn truncate_cached_pages(&self, len: u64) -> VfsResult<()> {
        let mut guard = self.shared.page_cache.lock();
        let keys = guard
            .keys()
            .filter(|&pn| u64::from(pn) * PAGE_SIZE as u64 >= len)
            .collect::<Vec<_>>();
        for pn in keys {
            guard.pop(pn);
        }
        Ok(())
    }

    fn set_len_inner(&self, len: u64) -> VfsResult<()> {
        let file = self.inner.entry().as_file()?;
        let mut guard = self.shared.page_cache.lock();
        let old_len = file.len()?;
        if old_len < len {
            return self.extend_len_locked(file, &mut guard, old_len, len);
        }
        file.set_len(len)?;
        if old_len > len {
            // For truncating, we need to remove all pages that are beyond the
            // new length
            // TODO(mivik): can this be more efficient?
            let keys = guard
                .keys()
                .filter(|&pn| u64::from(pn) * PAGE_SIZE as u64 >= len)
                .collect::<Vec<_>>();
            for pn in keys {
                if let Some(mut page) = guard.pop(pn)
                    && !self.in_memory
                {
                    // Don't write back pages since they're discarded
                    page.dirty = false;
                    self.shared.evict_page(file, pn, &mut page)?;
                }
            }
        }
        Ok(())
    }

    fn flush_pages_for_close(&self) -> VfsResult<Vec<(u32, PageCache)>> {
        let file = self.inner.entry().as_file()?;
        let mut pages = Vec::new();
        {
            let mut guard = self.shared.page_cache.lock();
            // Memory pressure may prevent retaining clean pages, but close
            // writeback must still flush every page in the cache.
            let retain = pages.try_reserve(guard.len()).is_ok();
            loop {
                let Some(pn) = guard.next_victim() else {
                    break;
                };
                {
                    let page = guard.get_mut(pn).unwrap();
                    self.shared.evict_page(file, pn, page)?;
                }
                if let Some(page) = guard.pop(pn)
                    && retain
                {
                    pages.push((pn, page));
                }
            }
            self.shared.materialize_len(file)?;
            file.sync(false)?;
        }
        Ok(pages)
    }

    /// Flushes dirty pages in place for an ext4 file whose clean pages can be
    /// parked as-is in the bounded reopen cache. Returns the cached page count.
    fn flush_pages_in_place(&self) -> VfsResult<usize> {
        let file = self.inner.entry().as_file()?;
        let mut guard = self.shared.page_cache.lock();
        let covers_eof = flush_dirty_pages_in_place(file, &mut guard)?;
        if covers_eof {
            self.shared.len_dirty.store(false, Ordering::Release);
        }
        let page_count = guard.len();
        drop(guard);
        self.shared.materialize_len(file)?;
        Ok(page_count)
    }

    fn discard_pages(&self) {
        self.shared.page_cache.lock().clear_discard();
    }

    /// Flushes all cached pages back to disk.
    pub fn sync(&self, data_only: bool) -> VfsResult<()> {
        if self.in_memory {
            return Ok(());
        }
        let file = self.inner.entry().as_file()?;
        let mut guard = self.shared.page_cache.lock();
        let has_listeners = !self.shared.evict_listeners.lock().is_empty();
        if reopen_cache::is_ext4_regular(&self.inner) && !has_listeners {
            // Unmapped ext4 files can retain clean pages across fsync. A failed
            // or short write leaves the page dirty for retry and never drops
            // cached dirty data.
            let covers_eof = flush_dirty_pages_in_place(file, &mut guard)?;
            if covers_eof {
                self.shared.len_dirty.store(false, Ordering::Release);
            }
            self.shared.materialize_len(file)?;
            file.sync(data_only)?;
            return Ok(());
        }
        // Mapped files and other filesystems keep the original eviction path,
        // which notifies listeners once for each page actually removed. Flush
        // in place before popping so a write failure keeps dirty pages cached.
        loop {
            let Some(pn) = guard.next_victim() else {
                break;
            };
            {
                let page = guard.get_mut(pn).unwrap();
                self.shared.evict_page(file, pn, page)?;
            }
            guard.pop(pn);
        }
        self.shared.materialize_len(file)?;
        file.sync(data_only)?;
        Ok(())
    }

    /// Returns a reference to the underlying [`Location`].
    pub fn location(&self) -> &Location {
        &self.inner
    }
}

impl Drop for CachedFile {
    fn drop(&mut self) {
        if self.in_memory {
            return;
        }
        let data = with_user_data(&self.inner, |guard| guard.get::<DiskFileData>());
        let Some(data) = data else {
            let last = self.shared.handles.fetch_sub(1, Ordering::AcqRel) == 1;
            if last && let Err(err) = self.sync(false) {
                warn!("Failed to sync file on drop: {err:?}");
            }
            return;
        };
        let mut slot = data.0.lock();
        let last = self.shared.handles.fetch_sub(1, Ordering::AcqRel) == 1;
        let current = matches!(
            slot.as_ref(),
            Some(DiskCacheState::Active(shared))
                if shared.upgrade().is_some_and(|shared| Arc::ptr_eq(&shared, &self.shared))
        );
        if !current {
            if last && let Err(err) = self.sync(false) {
                warn!("Failed to sync file on drop: {err:?}");
            }
            return;
        }
        if !last {
            // Another handle or mapping still owns this cache.
            return;
        }
        if !reopen_cache::is_valid(&self.inner) {
            *slot = None;
            self.discard_pages();
            return;
        }
        if reopen_cache::is_ext4_regular(&self.inner)
            && self.shared.evict_listeners.lock().is_empty()
        {
            match self.flush_pages_in_place() {
                Ok(page_count) => {
                    *slot = None;
                    reopen_cache::park(&self.inner, &self.shared, page_count);
                }
                Err(err) => {
                    warn!("Failed to sync file on drop: {err:?}");
                    *slot = Some(DiskCacheState::Retained(self.shared.clone()));
                }
            }
            return;
        }
        match self.flush_pages_for_close() {
            Ok(_pages) => {
                *slot = None;
            }
            Err(err) => {
                warn!("Failed to sync file on drop: {err:?}");
                *slot = Some(DiskCacheState::Retained(self.shared.clone()));
            }
        }
    }
}

fn flush_and_clear_shared(location: &Location, shared: &Arc<CachedFileShared>) -> VfsResult<()> {
    let file = location.entry().as_file()?;
    let mut guard = shared.page_cache.lock();
    loop {
        let Some(pn) = guard.next_victim() else {
            break;
        };
        {
            let page = guard.get_mut(pn).unwrap();
            shared.evict_page(file, pn, page)?;
        }
        guard.pop(pn);
    }
    shared.materialize_len(file)?;
    file.sync(false)?;
    Ok(())
}

#[inline(never)]
fn with_direct_coherence<T>(
    location: &Location,
    f: impl FnOnce(&Location) -> VfsResult<T>,
) -> VfsResult<T> {
    if !reopen_cache::is_ext4_regular(location) {
        return f(location);
    }
    // Serialize with cached open/close and invalidate both active and parked
    // pages around direct I/O. Cached operations on already-open handles are
    // cleared before and after the direct operation.
    let data = with_user_data(location, |guard| {
        guard.get_or_insert_with(DiskFileData::new)
    });
    let mut slot = data.0.lock();
    let flush_active = |slot: &mut Option<DiskCacheState>| -> VfsResult<()> {
        if let Some(shared) = DiskFileData::upgrade(slot.as_ref()) {
            flush_and_clear_shared(location, &shared)?;
            if matches!(slot.as_ref(), Some(DiskCacheState::Retained(_))) {
                *slot = None;
            }
        }
        Ok(())
    };
    let before = flush_active(&mut slot);
    reopen_cache::note_change(location);
    before?;
    let result = f(location);
    let after = flush_active(&mut slot);
    reopen_cache::note_change(location);
    match result {
        Err(err) => Err(err),
        Ok(value) => {
            after?;
            Ok(value)
        }
    }
}

/// Low-level interface for file operations.
#[derive(Clone)]
pub enum FileBackend {
    /// File I/O goes through the page cache.
    Cached(CachedFile),
    /// File I/O bypasses the page cache and hits the VFS directly.
    Direct(Location),
}

impl FileBackend {
    pub(crate) fn new_direct(location: Location) -> Self {
        Self::Direct(location)
    }

    pub(crate) fn new_cached(location: Location) -> Self {
        Self::Cached(CachedFile::get_or_create(location))
    }

    /// Reads data from the file at `offset` into `dst`.
    #[inline(always)]
    pub fn read_at(&self, mut dst: impl Write + IoBufMut, mut offset: u64) -> VfsResult<usize> {
        match self {
            Self::Cached(cached) => cached.read_at(dst, offset),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                let mut total = 0usize;
                while dst.remaining_mut() > 0 {
                    let before = dst.remaining_mut();
                    let n = dst.read_from(&mut axio::read_fn(|buf| {
                        loc.entry().as_file()?.read_at(buf, offset).inspect(|read| {
                            offset += *read as u64;
                        })
                    }))?;
                    if n == 0 {
                        break;
                    }
                    total += n;
                    // Slice destinations consume the read directly without
                    // advancing their remaining length; a short read is final.
                    if dst.remaining_mut() == before {
                        break;
                    }
                }
                Ok(total)
            }),
        }
    }

    #[inline(always)]
    fn read_fast<F>(&self, offset: u64, requested: usize, copy: &mut F) -> VfsResult<Option<usize>>
    where
        F: FnMut(&[u8]) -> VfsResult<usize>,
    {
        match self {
            Self::Cached(cached) => cached.read_fast(offset, requested, copy),
            Self::Direct(_) => Ok(None),
        }
    }

    #[inline(always)]
    fn write_at_fast<F>(
        &self,
        offset: u64,
        requested: usize,
        copy: &mut F,
    ) -> VfsResult<Option<usize>>
    where
        F: FnMut(&mut [u8]) -> VfsResult<usize>,
    {
        match self {
            Self::Cached(cached) => {
                let _guard = cached.append_lock.read();
                cached.write_fast(offset, requested, copy)
            }
            Self::Direct(_) => Ok(None),
        }
    }

    /// Writes `src` to the file at `offset` while the caller already holds
    /// this handle's cursor serialization (`File::write` non-append path).
    #[inline(always)]
    pub(crate) fn write_at_cursor(&self, src: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        match self {
            Self::Cached(cached) => cached.write_at_locked_unlocked(src, offset),
            Self::Direct(_) => self.write_at(src, offset),
        }
    }

    /// Writes `src` to the file at `offset`.
    #[inline(always)]
    pub fn write_at(&self, mut src: impl Read + IoBuf, mut offset: u64) -> VfsResult<usize> {
        match self {
            Self::Cached(cached) => cached.write_at(src, offset),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                let mut total = 0usize;
                while src.remaining() > 0 {
                    let before = src.remaining();
                    let n = src.write_to(&mut axio::write_fn(|buf| {
                        loc.entry()
                            .as_file()?
                            .write_at(buf, offset)
                            .inspect(|written| {
                                offset += *written as u64;
                            })
                    }))?;
                    if n == 0 {
                        break;
                    }
                    total += n;
                    if src.remaining() == before {
                        // Slice sources use a specialized `write_to` that does
                        // not advance the source; consume the bytes written.
                        let mut scratch = [0u8; 256];
                        let mut left = n;
                        while left > 0 {
                            let want = left.min(scratch.len());
                            let got = src.read(&mut scratch[..want])?;
                            if got == 0 {
                                return Err(VfsError::UnexpectedEof);
                            }
                            left -= got;
                        }
                    }
                }
                Ok(total)
            }),
        }
    }

    /// Writes the readable prefix of `src` to the file at `offset`.
    ///
    /// A read error after some bytes have been obtained returns the successfully
    /// written prefix instead of discarding it.
    #[inline(always)]
    pub fn write_at_prefix(&self, mut src: impl Read + IoBuf, mut offset: u64) -> VfsResult<usize> {
        match self {
            Self::Cached(cached) => cached.write_at_prefix(src, offset),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                let file = loc.entry().as_file()?;
                let mut written = 0usize;
                let mut buf = [0; PAGE_SIZE];
                while src.remaining() > 0 {
                    let requested = src.remaining().min(buf.len());
                    let read = match src.read(&mut buf[..requested]) {
                        Ok(read) if read <= requested => read,
                        Ok(_) => {
                            return if written > 0 {
                                Ok(written)
                            } else {
                                Err(VfsError::InvalidInput)
                            };
                        }
                        Err(error) => {
                            return if written > 0 {
                                Ok(written)
                            } else {
                                Err(error.into())
                            };
                        }
                    };
                    if read == 0 {
                        break;
                    }
                    if offset.checked_add(read as u64).is_none() {
                        return if written > 0 {
                            Ok(written)
                        } else {
                            Err(VfsError::InvalidInput)
                        };
                    }

                    let result = file.write_at(&buf[..read], offset);
                    let count = match result {
                        Ok(count) if count <= read => count,
                        Ok(_) => {
                            return if written > 0 {
                                Ok(written)
                            } else {
                                Err(VfsError::InvalidInput)
                            };
                        }
                        Err(error) => {
                            return if written > 0 { Ok(written) } else { Err(error) };
                        }
                    };
                    written += count;
                    offset += count as u64;
                    if count < read {
                        break;
                    }
                }
                Ok(written)
            }),
        }
    }

    /// Appends `src` to the end of the file. Returns `(bytes_written, new_end)`.
    #[inline(always)]
    pub fn append(&self, mut src: impl Read + IoBuf) -> VfsResult<(usize, u64)> {
        match self {
            Self::Cached(cached) => cached.append(src),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                let mut end = 0;
                let mut total = 0usize;
                while src.remaining() > 0 {
                    let before = src.remaining();
                    let n = src
                        .write_to(&mut axio::write_fn(|buf| {
                            loc.entry().as_file()?.append(buf).map(|(n, offset)| {
                                end = offset;
                                n
                            })
                        }))?;
                    if n == 0 {
                        break;
                    }
                    total += n;
                    if src.remaining() == before {
                        let mut scratch = [0u8; 256];
                        let mut left = n;
                        while left > 0 {
                            let want = left.min(scratch.len());
                            let got = src.read(&mut scratch[..want])?;
                            if got == 0 {
                                return Err(VfsError::UnexpectedEof);
                            }
                            left -= got;
                        }
                    }
                }
                Ok((total, end))
            }),
        }
    }

    /// Returns a reference to the underlying [`Location`].
    pub fn location(&self) -> &Location {
        match self {
            Self::Cached(cached) => cached.location(),
            Self::Direct(loc) => loc,
        }
    }

    /// Flushes cached data (and optionally metadata) to disk.
    pub fn sync(&self, data_only: bool) -> VfsResult<()> {
        match self {
            Self::Cached(cached) => cached.sync(data_only),
            Self::Direct(loc) => {
                with_direct_coherence(loc, |loc| loc.entry().as_file()?.sync(data_only))
            }
        }
    }

    /// Truncates or extends the file to `len` bytes.
    pub fn set_len(&self, len: u64) -> VfsResult<()> {
        match self {
            Self::Cached(cached) => cached.set_len(len),
            Self::Direct(loc) => {
                with_direct_coherence(loc, |loc| loc.entry().as_file()?.set_len(len))
            }
        }
    }
}

/// Provides `std::fs::File`-like interface.
pub struct File {
    inner: FileBackend,
    flags: AtomicU8,
    position: Option<Mutex<u64>>,
}

impl File {
    const TIME_READ: u8 = 1 << 5;
    const TIME_WRITE: u8 = 1 << 6;
    /// Creates a new [`File`] from a [`FileBackend`] and access flags.
    pub fn new(inner: FileBackend, flags: FileFlags) -> Self {
        let position = if inner.location().flags().contains(NodeFlags::STREAM) {
            None
        } else {
            Some(Mutex::new(if flags.contains(FileFlags::APPEND) {
                inner.location().len().unwrap_or_default()
            } else {
                0
            }))
        };
        Self {
            inner,
            flags: AtomicU8::new(flags.bits()),
            position,
        }
    }

    /// Opens an existing file for reading.
    pub fn open(context: &FsContext, path: impl AsRef<Path>) -> VfsResult<Self> {
        OpenOptions::new()
            .read(true)
            .open(context, path.as_ref())
            .and_then(OpenResult::into_file)
    }

    /// Opens a file for writing, creating it if it does not exist and
    /// truncating it if it does.
    pub fn create(context: &FsContext, path: impl AsRef<Path>) -> VfsResult<Self> {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(context, path.as_ref())
            .and_then(OpenResult::into_file)
    }

    /// Checks that the file has the required `flags` and returns the backend.
    pub fn access(&self, flags: FileFlags) -> VfsResult<&FileBackend> {
        let current = self.flags();
        if current.contains(flags) && !current.contains(FileFlags::PATH) {
            Ok(&self.inner)
        } else {
            Err(VfsError::BadFileDescriptor)
        }
    }

    /// Returns `true` if this is a path-only handle (no I/O permitted).
    pub fn is_path(&self) -> bool {
        self.flags().contains(FileFlags::PATH)
    }

    /// Returns the current access and status flags of this open file.
    pub fn flags(&self) -> FileFlags {
        FileFlags::from_bits_retain(self.flags.load(Ordering::Relaxed) & 0x1f)
    }

    /// Changes append mode without changing the original access rights.
    pub fn set_append(&self, append: bool) {
        if append {
            self.flags
                .fetch_or(FileFlags::APPEND.bits(), Ordering::Relaxed);
        } else {
            self.flags
                .fetch_and(!FileFlags::APPEND.bits(), Ordering::Relaxed);
        }
    }

    /// Returns a reference to the underlying [`FileBackend`].
    pub fn backend(&self) -> VfsResult<&FileBackend> {
        self.access(FileFlags::empty())?;
        Ok(&self.inner)
    }

    /// Returns a reference to the underlying [`Location`].
    pub fn location(&self) -> &Location {
        self.inner.location()
    }

    /// Reads a number of bytes starting from a given offset.
    #[inline(always)]
    pub fn read_at(&self, dst: impl Write + IoBufMut, offset: u64) -> VfsResult<usize> {
        if self.flags().bits() & (FileFlags::READ.bits() | FileFlags::PATH.bits())
            != FileFlags::READ.bits()
        {
            return Err(VfsError::BadFileDescriptor);
        }
        self.inner.read_at(dst, offset)
    }

    /// Writes a number of bytes starting from a given offset.
    #[inline(always)]
    pub fn write_at(&self, src: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        if self.flags().bits() & (FileFlags::WRITE.bits() | FileFlags::PATH.bits())
            != FileFlags::WRITE.bits()
        {
            return Err(VfsError::BadFileDescriptor);
        }
        self.inner.write_at(src, offset)
    }

    /// Writes the readable prefix of `src` at an explicit file offset.
    ///
    /// If reading `src` fails after some bytes have been obtained, returns the
    /// successfully written prefix.
    #[inline(always)]
    pub fn write_at_prefix(&self, src: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        if self.flags().bits() & (FileFlags::WRITE.bits() | FileFlags::PATH.bits())
            != FileFlags::WRITE.bits()
        {
            return Err(VfsError::BadFileDescriptor);
        }
        self.inner.write_at_prefix(src, offset)
    }

    /// Fast cursor read for a cached disk file; returns `None` to fall back.
    #[inline(always)]
    pub fn read_cursor_fast<F>(&self, requested: usize, copy: &mut F) -> axio::Result<Option<usize>>
    where
        F: FnMut(&[u8]) -> VfsResult<usize>,
    {
        let flags = self.mark_flags(Self::TIME_READ);
        if flags.bits() & (FileFlags::READ.bits() | FileFlags::PATH.bits())
            != FileFlags::READ.bits()
        {
            return Err(VfsError::BadFileDescriptor.into());
        }
        if requested == 0 {
            return Ok(None);
        }
        let Some(pos) = self.position.as_ref() else {
            return Ok(None);
        };
        let mut pos = pos.lock();
        let offset = *pos;
        let Some(n) = self.inner.read_fast(offset, requested, copy)? else {
            return Ok(None);
        };
        *pos += n as u64;
        Ok(Some(n))
    }

    /// Fast positional read for a cached disk file; returns `None` to fall back.
    #[inline(always)]
    pub fn read_at_fast<F>(
        &self,
        offset: u64,
        requested: usize,
        copy: &mut F,
    ) -> VfsResult<Option<usize>>
    where
        F: FnMut(&[u8]) -> VfsResult<usize>,
    {
        if self.flags().bits() & (FileFlags::READ.bits() | FileFlags::PATH.bits())
            != FileFlags::READ.bits()
        {
            return Err(VfsError::BadFileDescriptor);
        }
        self.inner.read_fast(offset, requested, copy)
    }

    /// Fast positional write for a cached disk file; returns `None` to fall back.
    #[inline(always)]
    pub fn write_at_fast<F>(
        &self,
        offset: u64,
        requested: usize,
        copy: &mut F,
    ) -> VfsResult<Option<usize>>
    where
        F: FnMut(&mut [u8]) -> VfsResult<usize>,
    {
        if self.flags().bits() & (FileFlags::WRITE.bits() | FileFlags::PATH.bits())
            != FileFlags::WRITE.bits()
        {
            return Err(VfsError::BadFileDescriptor);
        }
        self.inner.write_at_fast(offset, requested, copy)
    }

    /// Records a read/write access in the same atomic word as the flags.
    #[cfg(feature = "times")]
    #[inline(always)]
    fn mark_flags(&self, mask: u8) -> FileFlags {
        let raw = self.flags.load(Ordering::Relaxed);
        if raw & mask != mask {
            self.flags.fetch_or(mask, Ordering::Release);
        }
        FileFlags::from_bits_retain(raw & 0x1f)
    }

    #[cfg(not(feature = "times"))]
    #[inline(always)]
    fn mark_flags(&self, _mask: u8) -> FileFlags {
        self.flags()
    }

    /// Attempts to sync OS-internal file content and metadata to disk.
    ///
    /// If `data_only` is `true`, only the file data is synced, not the
    /// metadata.
    pub fn sync(&self, data_only: bool) -> VfsResult<()> {
        self.access(FileFlags::empty())?;
        self.inner.sync(data_only)
    }

    /// Reads data from the current position, advancing the cursor.
    #[inline(always)]
    pub fn read(&self, dst: impl Write + IoBufMut) -> axio::Result<usize> {
        let flags = self.mark_flags(Self::TIME_READ);
        if flags.bits() & (FileFlags::READ.bits() | FileFlags::PATH.bits())
            != FileFlags::READ.bits()
        {
            return Err(VfsError::BadFileDescriptor.into());
        }
        if let Some(pos) = self.position.as_ref() {
            let mut pos = pos.lock();
            self.inner.read_at(dst, *pos).inspect(|n| {
                *pos += *n as u64;
            })
        } else {
            self.inner.read_at(dst, 0)
        }
    }

    /// Writes data at the current position (or appends), advancing the cursor.
    #[inline(always)]
    pub fn write(&self, src: impl Read + IoBuf) -> axio::Result<usize> {
        let flags = self.mark_flags(Self::TIME_READ | Self::TIME_WRITE);
        if flags.bits() & (FileFlags::WRITE.bits() | FileFlags::PATH.bits())
            != FileFlags::WRITE.bits()
        {
            return Err(VfsError::BadFileDescriptor.into());
        }
        if let Some(pos) = self.position.as_ref() {
            let mut pos = pos.lock();
            if flags.contains(FileFlags::APPEND) {
                let (written, new_size) = self.inner.append(src)?;
                *pos = new_size;
                Ok(written)
            } else {
                let written = self.inner.write_at_cursor(src, *pos)?;
                *pos += written as u64;
                Ok(written)
            }
        } else {
            Ok(self.inner.write_at(src, 0)?)
        }
    }

    /// Flushes any internally buffered data. Currently a no-op.
    pub fn flush(&self) -> axio::Result {
        self.access(FileFlags::empty())?;
        Ok(())
    }
}

impl Read for &File {
    fn read(&mut self, buf: &mut [u8]) -> axio::Result<usize> {
        (*self).read(buf)
    }
}

impl Write for &File {
    fn write(&mut self, buf: &[u8]) -> axio::Result<usize> {
        (*self).write(buf)
    }

    fn flush(&mut self) -> axio::Result {
        (*self).flush()
    }
}

impl Seek for &File {
    fn seek(&mut self, pos: SeekFrom) -> axio::Result<u64> {
        self.access(FileFlags::empty())?;

        if let Some(guard) = self.position.as_ref() {
            let mut guard = guard.lock();
            let new_pos = match pos {
                SeekFrom::Start(pos) => pos,
                SeekFrom::End(off) => {
                    let size = self.access(FileFlags::empty())?.location().len()?;
                    size.checked_add_signed(off).ok_or(VfsError::InvalidInput)?
                }
                SeekFrom::Current(off) => guard
                    .checked_add_signed(off)
                    .ok_or(VfsError::InvalidInput)?,
            };
            *guard = new_pos;
            Ok(new_pos)
        } else {
            Ok(0)
        }
    }
}

impl Pollable for File {
    fn poll(&self) -> IoEvents {
        self.inner.location().poll()
    }

    fn register(&self, context: &mut Context<'_>, events: IoEvents) {
        self.inner.location().register(context, events)
    }

    fn unregister(&self, waker: &core::task::Waker, events: IoEvents) {
        self.inner.location().unregister(waker, events)
    }
}

#[cfg(feature = "times")]
impl Drop for File {
    fn drop(&mut self) {
        let flags = self.flags.load(Ordering::Acquire);
        if flags & (Self::TIME_READ | Self::TIME_WRITE) != 0 {
            let mut update = axfs_ng_vfs::MetadataUpdate::default();
            if flags & Self::TIME_READ != 0 {
                update.atime = Some(axhal::time::wall_time());
            }
            if flags & Self::TIME_WRITE != 0 {
                update.mtime = Some(axhal::time::wall_time());
            }
            if let Err(err) = self.inner.location().update_metadata(update) {
                warn!("Failed to update file times on drop: {err:?}");
            }
        }
    }
}

#[cfg(feature = "ext4")]
pub(crate) fn invalidate_reopen_cache_key(key: crate::fs::ext4::InodeCacheKey) {
    reopen_cache::invalidate_key(key);
}

#[cfg(feature = "ext4")]
mod reopen_cache {
    use core::{num::NonZeroUsize, time::Duration};

    use super::*;
    use crate::fs::ext4::{InodeCacheKey, InodeCacheState};

    /// Explicit global upper bound for clean pages kept across the last close.
    const MAX_REOPEN_CACHE_PAGES: usize = 16 * 1024 * 1024 / PAGE_SIZE;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct FileFingerprint {
        size: u64,
        blocks: u64,
        mtime: Duration,
        ctime: Duration,
    }

    impl FileFingerprint {
        fn from_location(location: &Location) -> Option<Self> {
            let metadata = location.metadata().ok()?;
            Some(Self {
                size: metadata.size,
                blocks: metadata.blocks,
                mtime: metadata.mtime,
                ctime: metadata.ctime,
            })
        }
    }

    fn state_for(location: &Location) -> Option<Arc<InodeCacheState>> {
        if location.node_type() != NodeType::RegularFile {
            return None;
        }
        let inode = location.entry().downcast::<crate::fs::ext4::Inode>().ok()?;
        Some(inode.cache_state().clone())
    }

    struct ParkedFile {
        shared: Arc<CachedFileShared>,
        fingerprint: FileFingerprint,
        page_count: usize,
    }

    struct ReopenCache {
        files: LruCache<InodeCacheKey, ParkedFile>,
        total_pages: usize,
    }

    static CACHE: SpinMutex<Option<ReopenCache>> = SpinMutex::new(None);

    fn with_cache<R>(f: impl FnOnce(&mut ReopenCache) -> R) -> R {
        let mut guard = CACHE.lock();
        let cache = guard.get_or_insert_with(|| ReopenCache {
            files: LruCache::new(NonZeroUsize::new(MAX_REOPEN_CACHE_PAGES).unwrap()),
            total_pages: 0,
        });
        f(cache)
    }

    pub(super) fn is_valid(location: &Location) -> bool {
        state_for(location).is_none_or(|state| state.is_valid())
    }

    pub(super) fn is_ext4_regular(location: &Location) -> bool {
        location.node_type() == NodeType::RegularFile
            && location
                .entry()
                .downcast::<crate::fs::ext4::Inode>()
                .is_ok()
    }

    fn remove_key(cache: &mut ReopenCache, key: &InodeCacheKey) -> Option<ParkedFile> {
        let parked = cache.files.pop(key)?;
        cache.total_pages = cache.total_pages.saturating_sub(parked.page_count);
        Some(parked)
    }

    pub(super) fn invalidate_key(_key: InodeCacheKey) {
        // Eviction is lazy: `note_change` already bumped the inode cache
        // version, and `take` revalidates both the cache state/version and the
        // file fingerprint before returning an entry. Keeping the stale slot
        // avoids taking the global reopen-cache lock on every metadata
        // change; the entry is replaced on the next `park` for this key or
        // reclaimed by the bounded LRU/reclaim paths.
    }

    pub(super) fn note_change(location: &Location) {
        let Some(state) = state_for(location) else {
            return;
        };
        state.mark_changed();
        invalidate_key(state.key());
    }

    pub(super) fn take(location: &Location) -> Option<Arc<CachedFileShared>> {
        let Some(state) = state_for(location) else {
            return None;
        };
        let version = state.version();
        if !state.is_valid() {
            invalidate_key(state.key());
            return None;
        }
        let Some(fingerprint) = FileFingerprint::from_location(location) else {
            invalidate_key(state.key());
            return None;
        };
        let key = state.key();
        let parked = with_cache(|cache| {
            let parked = remove_key(cache, &key)?;
            if !state.is_valid() || state.version() != version {
                return None;
            }
            (parked.fingerprint == fingerprint).then_some(parked)
        });
        let parked = parked?;
        if !state.is_valid() || state.version() != version {
            return None;
        }
        Some(parked.shared)
    }

    pub(super) fn park(location: &Location, shared: &Arc<CachedFileShared>, page_count: usize) {
        if page_count == 0 {
            return;
        }
        let Some(state) = state_for(location) else {
            return;
        };
        let version = state.version();
        if !state.is_valid() {
            return;
        }
        let Some(fingerprint) = FileFingerprint::from_location(location) else {
            return;
        };
        if page_count > MAX_REOPEN_CACHE_PAGES {
            return;
        }
        let key = state.key();
        with_cache(|cache| {
            if !state.is_valid() || state.version() != version {
                return;
            }
            let _ = remove_key(cache, &key);
            while cache.total_pages.saturating_add(page_count) > MAX_REOPEN_CACHE_PAGES {
                let Some((_, old)) = cache.files.pop_lru() else {
                    break;
                };
                cache.total_pages = cache.total_pages.saturating_sub(old.page_count);
                drop(old);
            }
            if cache.total_pages.saturating_add(page_count) <= MAX_REOPEN_CACHE_PAGES {
                cache.files.put(
                    key,
                    ParkedFile {
                        shared: shared.clone(),
                        fingerprint,
                        page_count,
                    },
                );
                cache.total_pages += page_count;
            }
        });
    }

    pub(super) fn reclaim_pressure() {
        let limit = CACHE_GROWTH_LIMIT / PAGE_SIZE;
        if global_allocator().usage(UsageKind::PageCache) < CACHE_GROWTH_LIMIT
            && global_allocator().available_pages() >= limit
        {
            return;
        }
        with_cache(|cache| {
            while cache.total_pages > 0
                && (global_allocator().usage(UsageKind::PageCache) >= CACHE_GROWTH_LIMIT
                    || global_allocator().available_pages() < limit)
            {
                let Some((_, old)) = cache.files.pop_lru() else {
                    break;
                };
                cache.total_pages = cache.total_pages.saturating_sub(old.page_count);
                drop(old);
            }
        });
    }
}

#[cfg(not(feature = "ext4"))]
mod reopen_cache {
    use super::*;

    pub(super) fn is_valid(_location: &Location) -> bool {
        true
    }

    pub(super) fn is_ext4_regular(_location: &Location) -> bool {
        false
    }

    pub(super) fn note_change(_location: &Location) {}

    pub(super) fn take(_location: &Location) -> Option<Arc<CachedFileShared>> {
        None
    }

    pub(super) fn park(_location: &Location, _shared: &Arc<CachedFileShared>, _page_count: usize) {}

    pub(super) fn reclaim_pressure() {}
}
