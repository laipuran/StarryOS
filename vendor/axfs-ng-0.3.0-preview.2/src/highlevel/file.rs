use alloc::{
    boxed::Box,
    sync::{Arc, Weak},
    vec::Vec,
};
use core::{
    ops::Range,
    sync::atomic::{AtomicU8, AtomicUsize, Ordering},
    task::Context,
};

use axalloc::{UsageKind, global_allocator};
use axfs_ng_vfs::{
    FileNode, Location, NodeFlags, NodePermission, NodeType, VfsError, VfsResult, path::Path,
};
use axhal::mem::{PhysAddr, VirtAddr, virt_to_phys};
use axio::{SeekFrom, prelude::*};
use axpoll::{IoEvents, Pollable};
use axsync::Mutex;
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

        Ok(if loc.is_dir() {
            OpenResult::Dir(loc)
        } else {
            // TODO(mivik): is this correct?
            let non_cacheable_type = matches!(
                loc.metadata()?.node_type,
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

struct CachedFileShared {
    page_cache: Mutex<LruCache<u32, PageCache>>,
    evict_listeners: Mutex<LinkedList<EvictListenerAdapter>>,
    /// Number of live `CachedFile` handles for disk-backed caches.
    handles: AtomicUsize,
}

impl CachedFileShared {
    pub fn new() -> Self {
        Self {
            page_cache: Mutex::new(LruCache::unbounded()),
            evict_listeners: Mutex::new(LinkedList::default()),
            handles: AtomicUsize::new(1),
        }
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

/// A file handle with an LRU page cache for buffered I/O.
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

struct InMemoryFileData(Arc<CachedFileShared>);

struct DiskFileData(Mutex<Option<Weak<CachedFileShared>>>);

impl DiskFileData {
    fn new() -> Self {
        Self(Mutex::new(None))
    }
}

impl CachedFile {
    /// Returns an existing cached file for `location`, or creates a new one.
    pub fn get_or_create(location: Location) -> Self {
        let in_memory = location.filesystem().name() == "tmpfs";

        let shared = if in_memory {
            let mut guard = location.user_data();
            let data = guard
                .get_or_insert_with(|| InMemoryFileData(Arc::new(CachedFileShared::new())));
            let shared = data.0.clone();
            drop(guard);
            shared
        } else {
            let data = {
                let mut guard = location.user_data();
                guard.get_or_insert_with(DiskFileData::new)
            };
            let mut slot = data.0.lock();
            if let Some(shared) = slot.as_ref().and_then(Weak::upgrade) {
                shared.handles.fetch_add(1, Ordering::Relaxed);
                drop(slot);
                shared
            } else {
                let shared = Arc::new(CachedFileShared::new());
                reopen_cache::restore(&location, &shared);
                *slot = Some(Arc::downgrade(&shared));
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
        cache: &'a mut LruCache<u32, PageCache>,
        pn: u32,
    ) -> VfsResult<(&'a mut PageCache, Option<(u32, PageCache)>)> {
        // TODO: Matching the result of `get_mut` confuses compiler. See
        // https://users.rust-lang.org/t/return-do-not-release-mutable-borrow/55757.
        if cache.contains(&pn) {
            return Ok((cache.get_mut(&pn).unwrap(), None));
        }
        if !self.in_memory
            && (global_allocator().usages().get(UsageKind::PageCache) >= CACHE_GROWTH_LIMIT
                || global_allocator().available_pages() < CACHE_GROWTH_LIMIT / PAGE_SIZE)
        {
            reopen_cache::reclaim_pressure();
        }
        let mut evicted = None;
        // Grow active files on demand. Keep the original eviction policy under
        // memory pressure and avoid reserving a large hash table for every open.
        if !self.in_memory
            && cache.len() >= BASE_CACHE_PAGES
            && (cache.len() >= MAX_CACHE_PAGES
                || global_allocator().usages().get(UsageKind::PageCache) >= CACHE_GROWTH_LIMIT
                || global_allocator().available_pages() < CACHE_GROWTH_LIMIT / PAGE_SIZE)
        {
            // Cache is full, flush and remove the least recently used page. On
            // writeback failure the page stays dirty in the cache for retry.
            if let Some(pn) = cache.peek_lru().map(|(&pn, _)| pn) {
                {
                    let page = cache.get_mut(&pn).unwrap();
                    self.shared.evict_page(file, pn, page)?;
                }
                evicted = cache.pop(&pn).map(|page| (pn, page));
            }
        }

        // Page not in cache, read it
        let mut page = PageCache::new(self.inner.filesystem().reserve_page()?, self.in_memory)?;
        if self.in_memory {
            page.data().fill(0);
        } else {
            let n = file.read_at(page.data(), pn as u64 * PAGE_SIZE as u64)?;
            page.data()[n..].fill(0);
        }
        cache.put(pn, page);
        Ok((cache.get_mut(&pn).unwrap(), evicted))
    }

    /// Invokes `f` with the cached page at `pn`, or `None` if it is not cached.
    pub fn with_page<R>(&self, pn: u32, f: impl FnOnce(Option<&mut PageCache>) -> R) -> R {
        f(self.shared.page_cache.lock().get_mut(&pn))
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
        let (page, evicted) = self.page_or_insert(self.inner.entry().as_file()?, &mut guard, pn)?;
        f(page, evicted)
    }

    #[inline(never)]
    fn with_pages<T>(
        &self,
        range: Range<u64>,
        page_initial: impl FnOnce(&FileNode) -> VfsResult<T>,
        mut page_each: impl FnMut(T, &mut PageCache, Range<usize>) -> VfsResult<T>,
    ) -> VfsResult<T> {
        let file = self.inner.entry().as_file()?;
        let mut initial = page_initial(file)?;
        let start_page = (range.start / PAGE_SIZE as u64) as u32;
        let end_page = range.end.div_ceil(PAGE_SIZE as u64) as u32;
        let mut page_offset = (range.start % PAGE_SIZE as u64) as usize;
        for pn in start_page..end_page {
            let page_start = pn as u64 * PAGE_SIZE as u64;

            let mut guard = self.shared.page_cache.lock();
            let page = self.page_or_insert(file, &mut guard, pn)?.0;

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
    pub fn read_at(&self, mut dst: impl Write + IoBufMut, offset: u64) -> VfsResult<usize> {
        let len = self.inner.len()?;
        let end = (offset + dst.remaining_mut() as u64).min(len);
        if end <= offset {
            return Ok(0);
        }
        if self.in_memory {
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
            return Ok((pos - offset) as usize);
        }
        let start_page = offset / PAGE_SIZE as u64;
        if start_page == (end - 1) / PAGE_SIZE as u64
            && let Ok(page_key) = u32::try_from(start_page)
        {
            let page_offset = (offset % PAGE_SIZE as u64) as usize;
            let count = (end - offset) as usize;
            let mut guard = self.shared.page_cache.lock();
            if let Some(page) = guard.get_mut(&page_key) {
                let read = dst.write(&page.data()[page_offset..page_offset + count])?;
                return Ok(read);
            }
        }
        self.with_pages(
            offset..end,
            |_| Ok(0),
            |read, page, range| {
                let len = range.end - range.start;
                dst.write(&page.data()[range.start..range.end])?;
                Ok(read + len)
            },
        )
    }

    fn write_at_locked(&self, mut buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        if self.in_memory {
            return self.write_at_prefix_locked(buf, offset);
        }
        let end = offset + buf.remaining() as u64;
        let start_page = offset / PAGE_SIZE as u64;
        if end > offset
            && start_page == (end - 1) / PAGE_SIZE as u64
            && let Ok(page_key) = u32::try_from(start_page)
        {
            let page_offset = (offset % PAGE_SIZE as u64) as usize;
            let count = (end - offset) as usize;
            let file = self.inner.entry().as_file()?;
            let mut guard = self.shared.page_cache.lock();
            let len = file.len()?;
            if end <= len
                && let Some(page) = guard.get_mut(&page_key)
            {
                let read = buf.read(&mut page.data()[page_offset..page_offset + count])?;
                if read > 0 {
                    page.dirty = true;
                }
                return Ok(read);
            }
            self.extend_len_locked(file, &mut guard, len, end)?;
            let page = self.page_or_insert(file, &mut guard, page_key)?.0;
            let read = buf.read(&mut page.data()[page_offset..page_offset + count])?;
            if read > 0 || (end > len && len / PAGE_SIZE as u64 == start_page) {
                page.dirty = true;
            }
            return Ok(read);
        }
        self.with_pages(
            offset..end,
            |file| {
                // A sparse write can expose the cached tail of a truncated file.
                let mut cache = self.shared.page_cache.lock();
                self.extend_len_locked(file, &mut cache, file.len()?, end)?;
                Ok(0)
            },
            |written, page, range| {
                let len = range.end - range.start;
                buf.read(&mut page.data()[range.start..range.end])?;
                if !self.in_memory {
                    page.dirty = true;
                }
                Ok(written + len)
            },
        )
    }

    /// Writes `buf` to the file at `offset`.
    pub fn write_at(&self, buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        let _guard = self.append_lock.read();
        self.write_at_locked(buf, offset)
    }

    #[inline(never)]
    fn extend_len_locked(
        &self,
        file: &FileNode,
        cache: &mut LruCache<u32, PageCache>,
        old_len: u64,
        len: u64,
    ) -> VfsResult<()> {
        if len <= old_len {
            return Ok(());
        }
        file.set_len(len)?;

        let old_last_page = (old_len / PAGE_SIZE as u64) as u32;
        if let Some(page) = cache.get_mut(&old_last_page) {
            let page_start = old_last_page as u64 * PAGE_SIZE as u64;
            let old_page_offset = (old_len - page_start) as usize;
            let new_page_offset = (len - page_start).min(PAGE_SIZE as u64) as usize;
            page.data()[old_page_offset..new_page_offset].fill(0);
        }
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
        let mut buf = [0; PAGE_SIZE];

        while src.remaining() > 0 {
            let page_offset = (offset % PAGE_SIZE as u64) as usize;
            let requested = src.remaining().min(PAGE_SIZE - page_offset);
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
                let old_len = file.len()?;
                {
                    let (page, _) = self.page_or_insert(file, &mut cache, page_number)?;
                    if page_start >= old_len {
                        page.data().fill(0);
                    }
                }
                self.extend_len_locked(file, &mut cache, old_len, end)?;
                let page = cache.get_mut(&page_number).unwrap();
                page.data()[page_offset..page_offset + read].copy_from_slice(&buf[..read]);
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
    pub fn write_at_prefix(&self, buf: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        let _guard = self.append_lock.read();
        self.write_at_prefix_locked(buf, offset)
    }

    /// Appends `buf` to the end of the file. Returns `(bytes_written, new_end)`.
    pub fn append(&self, buf: impl Read + IoBuf) -> VfsResult<(usize, u64)> {
        let _guard = self.append_lock.write();
        let file = self.inner.entry().as_file()?;
        let len = file.len()?;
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
                if !cache.contains(&pn) {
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
                cache.pop(&pn);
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
        for (&pn, _) in cache.iter() {
            let start = u64::from(pn) * size;
            if range.start <= start && start + size <= range.end {
                remove.try_reserve(1).map_err(|_| VfsError::NoMemory)?;
                remove.push(pn);
            }
        }
        for pn in remove {
            cache.pop(&pn);
        }
        for pn in [range.start / size, (range.end - 1) / size] {
            if let Ok(key) = u32::try_from(pn)
                && let Some(page) = cache.get_mut(&key)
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
                .iter()
                .map(|(k, _)| *k)
                .filter(|it| u64::from(*it) * PAGE_SIZE as u64 >= len)
                .collect::<Vec<_>>();
            for pn in keys {
                if let Some(mut page) = guard.pop(&pn)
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
                let Some(pn) = guard.peek_lru().map(|(&pn, _)| pn) else {
                    break;
                };
                {
                    let page = guard.get_mut(&pn).unwrap();
                    self.shared.evict_page(file, pn, page)?;
                }
                if let Some(page) = guard.pop(&pn)
                    && retain
                {
                    pages.push((pn, page));
                }
            }
            file.sync(false)?;
        }
        Ok(pages)
    }

    fn discard_pages(&self) {
        let mut guard = self.shared.page_cache.lock();
        while let Some((_, mut page)) = guard.pop_lru() {
            page.dirty = false;
        }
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
            for (&pn, page) in guard.iter_mut() {
                if !page.dirty {
                    continue;
                }
                let page_start = pn as u64 * PAGE_SIZE as u64;
                let len = (file.len()?.saturating_sub(page_start)).min(PAGE_SIZE as u64) as usize;
                if len > 0 {
                    write_page_fully(file, &page.data()[..len], page_start)?;
                }
                page.dirty = false;
            }
            file.sync(data_only)?;
            return Ok(());
        }
        // Mapped files and other filesystems keep the original eviction path,
        // which notifies listeners once for each page actually removed. Flush
        // in place before popping so a write failure keeps dirty pages cached.
        loop {
            let Some(pn) = guard.peek_lru().map(|(&pn, _)| pn) else {
                break;
            };
            {
                let page = guard.get_mut(&pn).unwrap();
                self.shared.evict_page(file, pn, page)?;
            }
            guard.pop(&pn);
        }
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
        let data = {
            let guard = self.inner.user_data();
            guard.get::<DiskFileData>()
        };
        let Some(data) = data else {
            let last = self.shared.handles.fetch_sub(1, Ordering::AcqRel) == 1;
            if last && let Err(err) = self.sync(false) {
                warn!("Failed to sync file on drop: {err:?}");
            }
            return;
        };
        let mut slot = data.0.lock();
        let last = self.shared.handles.fetch_sub(1, Ordering::AcqRel) == 1;
        let current = slot
            .as_ref()
            .and_then(Weak::upgrade)
            .is_some_and(|shared| Arc::ptr_eq(&shared, &self.shared));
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
        *slot = None;
        if !reopen_cache::is_valid(&self.inner) {
            self.discard_pages();
            return;
        }
        match self.flush_pages_for_close() {
            Ok(pages) => reopen_cache::park(&self.inner, pages),
            Err(err) => warn!("Failed to sync file on drop: {err:?}"),
        }
    }
}

fn flush_and_clear_shared(location: &Location, shared: &Arc<CachedFileShared>) -> VfsResult<()> {
    let file = location.entry().as_file()?;
    let mut guard = shared.page_cache.lock();
    loop {
        let Some(pn) = guard.peek_lru().map(|(&pn, _)| pn) else {
            break;
        };
        {
            let page = guard.get_mut(&pn).unwrap();
            shared.evict_page(file, pn, page)?;
        }
        guard.pop(&pn);
    }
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
    let data = {
        let mut guard = location.user_data();
        guard.get_or_insert_with(DiskFileData::new)
    };
    let slot = data.0.lock();
    let flush_active = || -> VfsResult<()> {
        if let Some(shared) = slot.as_ref().and_then(Weak::upgrade) {
            flush_and_clear_shared(location, &shared)?;
        }
        Ok(())
    };
    let before = flush_active();
    reopen_cache::note_change(location);
    before?;
    let result = f(location);
    let after = flush_active();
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
    pub fn read_at(&self, mut dst: impl Write + IoBufMut, mut offset: u64) -> VfsResult<usize> {
        match self {
            Self::Cached(cached) => cached.read_at(dst, offset),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                dst.read_from(&mut axio::read_fn(|buf| {
                    loc.entry().as_file()?.read_at(buf, offset).inspect(|read| {
                        offset += *read as u64;
                    })
                }))
            }),
        }
    }

    /// Writes `src` to the file at `offset`.
    pub fn write_at(&self, mut src: impl Read + IoBuf, mut offset: u64) -> VfsResult<usize> {
        match self {
            Self::Cached(cached) => cached.write_at(src, offset),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                src.write_to(&mut axio::write_fn(|buf| {
                    loc.entry()
                        .as_file()?
                        .write_at(buf, offset)
                        .inspect(|written| {
                            offset += *written as u64;
                        })
                }))
            }),
        }
    }

    /// Writes the readable prefix of `src` to the file at `offset`.
    ///
    /// A read error after some bytes have been obtained returns the successfully
    /// written prefix instead of discarding it.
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
    pub fn append(&self, mut src: impl Read + IoBuf) -> VfsResult<(usize, u64)> {
        match self {
            Self::Cached(cached) => cached.append(src),
            Self::Direct(loc) => with_direct_coherence(loc, |loc| {
                let mut end = 0;
                src.write_to(&mut axio::write_fn(|buf| {
                    loc.entry().as_file()?.append(buf).map(|(n, offset)| {
                        end = offset;
                        n
                    })
                }))
                .map(|n| (n, end))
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
    #[cfg(feature = "times")]
    access_flags: AtomicU8,
}

impl File {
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
            #[cfg(feature = "times")]
            access_flags: AtomicU8::new(0),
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
        FileFlags::from_bits_retain(self.flags.load(Ordering::Relaxed))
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
    pub fn read_at(&self, dst: impl Write + IoBufMut, offset: u64) -> VfsResult<usize> {
        self.access(FileFlags::READ)?.read_at(dst, offset)
    }

    /// Writes a number of bytes starting from a given offset.
    pub fn write_at(&self, src: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        self.access(FileFlags::WRITE)?.write_at(src, offset)
    }

    /// Writes the readable prefix of `src` at an explicit file offset.
    ///
    /// If reading `src` fails after some bytes have been obtained, returns the
    /// successfully written prefix.
    pub fn write_at_prefix(&self, src: impl Read + IoBuf, offset: u64) -> VfsResult<usize> {
        self.access(FileFlags::WRITE)?.write_at_prefix(src, offset)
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
    pub fn read(&self, dst: impl Write + IoBufMut) -> axio::Result<usize> {
        #[cfg(feature = "times")]
        {
            self.access_flags.fetch_or(1, Ordering::AcqRel);
        }
        if let Some(pos) = self.position.as_ref() {
            let mut pos = pos.lock();
            self.read_at(dst, *pos).inspect(|n| {
                *pos += *n as u64;
            })
        } else {
            self.read_at(dst, 0)
        }
    }

    /// Writes data at the current position (or appends), advancing the cursor.
    pub fn write(&self, src: impl Read + IoBuf) -> axio::Result<usize> {
        #[cfg(feature = "times")]
        {
            self.access_flags.fetch_or(3, Ordering::AcqRel);
        }
        if let Some(pos) = self.position.as_ref() {
            let mut pos = pos.lock();
            if let Ok(f) = self.access(FileFlags::WRITE | FileFlags::APPEND) {
                f.append(src).map(|(written, new_size)| {
                    *pos = new_size;
                    written
                })
            } else {
                self.write_at(src, *pos).inspect(|n| {
                    *pos += *n as u64;
                })
            }
        } else {
            self.write_at(src, 0)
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
}

#[cfg(feature = "times")]
impl Drop for File {
    fn drop(&mut self) {
        let flags = self.access_flags.load(Ordering::Acquire);
        if flags != 0 {
            let mut update = axfs_ng_vfs::MetadataUpdate::default();
            if flags & 1 != 0 {
                update.atime = Some(axhal::time::wall_time());
            }
            if flags & 2 != 0 {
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
    use super::*;
    use crate::fs::ext4::{InodeCacheKey, InodeCacheState};
    use core::{num::NonZeroUsize, time::Duration};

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
        let inode = location
            .entry()
            .downcast::<crate::fs::ext4::Inode>()
            .ok()?;
        Some(inode.cache_state().clone())
    }

    struct ParkedFile {
        pages: Vec<(u32, PageCache)>,
        fingerprint: FileFingerprint,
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
        cache.total_pages = cache.total_pages.saturating_sub(parked.pages.len());
        Some(parked)
    }

    pub(super) fn invalidate_key(key: InodeCacheKey) {
        with_cache(|cache| {
            let _ = remove_key(cache, &key);
        });
    }

    pub(super) fn note_change(location: &Location) {
        let Some(state) = state_for(location) else {
            return;
        };
        state.mark_changed();
        invalidate_key(state.key());
    }

    pub(super) fn restore(location: &Location, shared: &Arc<CachedFileShared>) {
        let Some(state) = state_for(location) else {
            return;
        };
        let version = state.version();
        if !state.is_valid() {
            invalidate_key(state.key());
            return;
        }
        let Some(fingerprint) = FileFingerprint::from_location(location) else {
            invalidate_key(state.key());
            return;
        };
        let key = state.key();
        let parked = with_cache(|cache| {
            let parked = remove_key(cache, &key)?;
            if !state.is_valid() || state.version() != version {
                return None;
            }
            (parked.fingerprint == fingerprint).then_some(parked)
        });
        if let Some(parked) = parked
            && state.is_valid()
            && state.version() == version
        {
            let mut cache = shared.page_cache.lock();
            for (pn, page) in parked.pages {
                cache.put(pn, page);
            }
        }
    }

    pub(super) fn park(location: &Location, pages: Vec<(u32, PageCache)>) {
        if pages.is_empty() {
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
        let page_count = pages.len();
        if page_count > MAX_REOPEN_CACHE_PAGES || pages.iter().any(|(_, page)| page.dirty) {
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
                cache.total_pages = cache.total_pages.saturating_sub(old.pages.len());
                drop(old);
            }
            if cache.total_pages.saturating_add(page_count) <= MAX_REOPEN_CACHE_PAGES {
                cache.files.put(
                    key,
                    ParkedFile {
                        pages,
                        fingerprint,
                    },
                );
                cache.total_pages += page_count;
            }
        });
    }

    pub(super) fn reclaim_pressure() {
        let limit = CACHE_GROWTH_LIMIT / PAGE_SIZE;
        if global_allocator().usages().get(UsageKind::PageCache) < CACHE_GROWTH_LIMIT
            && global_allocator().available_pages() >= limit
        {
            return;
        }
        with_cache(|cache| {
            while cache.total_pages > 0
                && (global_allocator().usages().get(UsageKind::PageCache) >= CACHE_GROWTH_LIMIT
                    || global_allocator().available_pages() < limit)
            {
                let Some((_, old)) = cache.files.pop_lru() else {
                    break;
                };
                cache.total_pages = cache.total_pages.saturating_sub(old.pages.len());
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

    pub(super) fn restore(_location: &Location, _shared: &Arc<CachedFileShared>) {}

    pub(super) fn park(_location: &Location, _pages: Vec<(u32, PageCache)>) {}

    pub(super) fn reclaim_pressure() {}
}
