// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{
    boxed::Box,
    sync::{Arc, Weak},
    vec::Vec,
};
use core::sync::atomic::{AtomicUsize, Ordering};

use axerrno::{AxError, AxResult};
use axfs::{CachedFile, FileFlags};
use axhal::paging::{MappingFlags, PageSize, PageTableCursor, PagingError};
use axsync::Mutex;
use memory_addr::{PAGE_SIZE_4K, VirtAddr, VirtAddrRange};

use super::{AddrSpace, Backend, BackendOps, PopulateCallback, pages_in};

/// Number of already-cached pages a file fault may map before and after the
/// faulting page. The window is bounded to at most 192 pages of resident cache
/// and maps a full 128-page forward run in one fault while still covering
/// preceding pages so backward access stays batched in both directions.
const FAULT_AROUND_BACK_PAGES: usize = 64;
const FAULT_AROUND_FORWARD_PAGES: usize = 128;

#[doc(hidden)]
pub struct FileBackendInner {
    start: VirtAddr,
    cache: CachedFile,
    flags: FileFlags,
    offset_page: u32,
    handle: AtomicUsize,
}
impl Drop for FileBackendInner {
    fn drop(&mut self) {
        let handle = self.handle.load(Ordering::Acquire);
        if handle != 0 {
            unsafe {
                self.cache.remove_evict_listener(handle);
            }
        }
    }
}
impl FileBackendInner {
    pub fn register_listener(self: &Arc<Self>, aspace: &Arc<Mutex<AddrSpace>>) {
        if self.handle.load(Ordering::Acquire) != 0 {
            panic!("Listener already registered");
        }
        let aspace = Arc::downgrade(aspace);
        let handle = self.cache.add_evict_listener({
            let this = Arc::downgrade(self);
            move |pn, _page| {
                let Some(this) = this.upgrade() else {
                    return;
                };
                let Some(aspace) = aspace.upgrade() else {
                    // The address space has been dropped, nothing to do.
                    return;
                };
                let Some(mut aspace) = aspace.try_lock() else {
                    // This can happen during the populate process, when new pages
                    // are being populated and old pages are being evicted. In this
                    // case, we delegate the unmapping to the populate process.
                    return;
                };
                this.on_evict(pn, &mut aspace);
            }
        });
        self.handle.store(handle, Ordering::Release);
    }

    fn on_evict(self: &Arc<Self>, pn: u32, aspace: &mut AddrSpace) {
        let Some(pn) = pn.checked_sub(self.offset_page) else {
            return;
        };
        let vaddr = self.start + pn as usize * PageSize::Size4K as usize;
        if !aspace.find_area(vaddr).is_some_and(
            |it| matches!(it.backend(), Backend::File(file) if Arc::ptr_eq(&file.0, self)),
        ) {
            // Ignore if the page is not controlled by this file mapping.
            return;
        }

        let pt = aspace.page_table_mut();
        match pt.cursor().unmap(vaddr) {
            Ok(_) | Err(PagingError::NotMapped) => {}
            Err(err) => {
                crate::taint::mark_warning();
                warn!("Failed to unmap page {vaddr:?}: {err:?}");
            }
        }
    }
}

/// File-backed mapping backend.
#[derive(Clone)]
pub struct FileBackend(Arc<FileBackendInner>);
impl FileBackend {
    pub(crate) fn check_flags(&self, flags: MappingFlags) -> AxResult {
        let mut required_flags = FileFlags::empty();
        if flags.contains(MappingFlags::READ) {
            required_flags |= FileFlags::READ;
        }
        if flags.contains(MappingFlags::WRITE) {
            required_flags |= FileFlags::WRITE;
        }

        if !self.0.flags.contains(required_flags) {
            return Err(AxError::PermissionDenied);
        }
        Ok(())
    }

    pub(crate) fn futex_key(&self, address: VirtAddr) -> (usize, Weak<dyn Send + Sync>) {
        let offset = self.0.offset_page as usize * PAGE_SIZE_4K + (address - self.0.start);
        (offset, self.0.cache.shared_identity())
    }

    pub(super) fn populate_fault(
        &self,
        vaddr: VirtAddr,
        flags: MappingFlags,
        access_flags: MappingFlags,
        area_range: VirtAddrRange,
        pt: &mut PageTableCursor,
    ) -> AxResult<(usize, Option<PopulateCallback>)> {
        let page_addr = VirtAddr::from(vaddr.as_usize() & !(PAGE_SIZE_4K - 1));
        let (mut pages, callback) = BackendOps::populate(
            self,
            VirtAddrRange::from_start_size(page_addr, PAGE_SIZE_4K),
            flags,
            access_flags,
            pt,
        )?;
        if pages == 0 {
            return Ok((pages, callback));
        }
        let window_start = VirtAddr::from(
            page_addr
                .as_usize()
                .saturating_sub(FAULT_AROUND_BACK_PAGES * PAGE_SIZE_4K),
        )
        .max(area_range.start)
        .max(self.0.start);
        let window_end = area_range
            .end
            .min(page_addr + FAULT_AROUND_FORWARD_PAGES * PAGE_SIZE_4K);
        if window_start >= window_end {
            return Ok((pages, callback));
        }
        let map_flags = if self.0.cache.in_memory() {
            flags
        } else {
            flags - MappingFlags::WRITE
        };
        let first_pn = self.0.offset_page + ((window_start - self.0.start) / PAGE_SIZE_4K) as u32;
        let end_pn = first_pn + ((window_end - window_start) / PAGE_SIZE_4K) as u32;
        let mapped = self
            .0
            .cache
            .with_present_pages(first_pn, end_pn, |pn, page| {
                let addr =
                    self.0.start + (pn as usize - self.0.offset_page as usize) * PAGE_SIZE_4K;
                match pt.map(addr, page.paddr(), PageSize::Size4K, map_flags) {
                    Ok(()) => Ok(true),
                    Err(PagingError::AlreadyMapped) => Ok(false),
                    Err(err) => {
                        warn!("Failed to map page {addr:?}: {err:?}");
                        Err(AxError::from(err))
                    }
                }
            });
        if let Ok(mapped) = mapped {
            pages += mapped;
        }
        Ok((pages, callback))
    }
}

impl BackendOps for FileBackend {
    fn page_size(&self) -> PageSize {
        PageSize::Size4K
    }

    fn map(
        &self,
        _range: VirtAddrRange,
        flags: MappingFlags,
        _pt: &mut PageTableCursor,
    ) -> AxResult {
        self.check_flags(flags)
    }

    fn unmap(&self, range: VirtAddrRange, pt: &mut PageTableCursor) -> AxResult {
        let mut next = range.start;
        while next < range.end {
            match pt.unmap(next) {
                Ok(_) => next += PAGE_SIZE_4K,
                Err(PagingError::NotMapped) => {
                    let next_start = next + PAGE_SIZE_4K;
                    if next_start >= range.end {
                        break;
                    }
                    let Some(addr) = pt.next_leaf(next_start, range.end) else {
                        break;
                    };
                    next = addr;
                }
                Err(err) => {
                    warn!("Failed to unmap page {next:?}: {err:?}");
                    return Err(AxError::from(err));
                }
            }
        }
        Ok(())
    }

    fn on_protect(
        &self,
        _range: VirtAddrRange,
        new_flags: MappingFlags,
        _pt: &mut PageTableCursor,
    ) -> AxResult {
        self.check_flags(new_flags)
    }

    fn populate(
        &self,
        range: VirtAddrRange,
        flags: MappingFlags,
        access_flags: MappingFlags,
        pt: &mut PageTableCursor,
    ) -> AxResult<(usize, Option<PopulateCallback>)> {
        let mut pages = 0;
        let mut to_be_evicted = Vec::new();
        let start_page = ((range.start - self.0.start) / PAGE_SIZE_4K) as u32 + self.0.offset_page;
        for (i, addr) in pages_in(range, PageSize::Size4K)?.enumerate() {
            let pn = start_page + i as u32;
            match pt.query(addr) {
                Ok((paddr, page_flags, _)) => {
                    if access_flags.contains(MappingFlags::WRITE)
                        && !page_flags.contains(MappingFlags::WRITE)
                    {
                        let in_memory = self.0.cache.in_memory();
                        self.0.cache.with_page(pn, |page| {
                            if !in_memory {
                                page.expect("page should be present").mark_dirty();
                            }
                            pt.remap(addr, paddr, flags)?;
                            pages += 1;
                            AxResult::Ok(())
                        })?;
                    } else if page_flags.contains(access_flags) {
                        pages += 1;
                    }
                }
                // If the page is not mapped, try map it.
                Err(PagingError::NotMapped) => {
                    let map_flags = if self.0.cache.in_memory() {
                        // For in memory files, we don't need to (and also
                        // musn't) mark them dirty, so we can use the original
                        // flags.
                        flags
                    } else {
                        flags - MappingFlags::WRITE
                    };
                    self.0.cache.with_page_or_insert(pn, |page, evicted| {
                        if let Some((pn, _)) = evicted {
                            to_be_evicted.push(pn);
                        }
                        pt.map(addr, page.paddr(), PageSize::Size4K, map_flags)?;
                        pages += 1;
                        Ok(())
                    })?;
                }
                Err(_) => return Err(AxError::BadAddress),
            }
        }
        Ok((
            pages,
            if to_be_evicted.is_empty() {
                None
            } else {
                let inner = self.0.clone();
                Some(Box::new(move |aspace: &mut AddrSpace| {
                    for pn in to_be_evicted {
                        inner.on_evict(pn, aspace);
                    }
                }))
            },
        ))
    }

    fn clone_map(
        &self,
        _range: VirtAddrRange,
        _flags: MappingFlags,
        _old_pt: &mut PageTableCursor,
        _new_pt: &mut PageTableCursor,
        new_aspace: &Arc<Mutex<AddrSpace>>,
        _copy_budget: &mut usize,
    ) -> AxResult<Backend> {
        let inner = Arc::new(FileBackendInner {
            start: self.0.start,
            cache: self.0.cache.clone(),
            flags: self.0.flags,
            offset_page: self.0.offset_page,
            handle: AtomicUsize::new(0),
        });
        inner.register_listener(new_aspace);
        Ok(Backend::File(FileBackend(inner)))
    }
}

impl Backend {
    pub fn new_file(
        start: VirtAddr,
        cache: CachedFile,
        flags: FileFlags,
        offset: usize,
        aspace: &Arc<Mutex<AddrSpace>>,
    ) -> Self {
        let offset_page = (offset / PAGE_SIZE_4K) as u32;
        let inner = Arc::new(FileBackendInner {
            start,
            cache,
            flags,
            offset_page,
            handle: AtomicUsize::new(0),
        });
        inner.register_listener(aspace);
        Self::File(FileBackend(inner))
    }

    /// Creates a new file mapping for `start` over the same file cache and offset.
    pub fn new_file_like(&self, start: VirtAddr, aspace: &Arc<Mutex<AddrSpace>>) -> Option<Self> {
        let Self::File(file) = self else {
            return None;
        };
        let inner = Arc::new(FileBackendInner {
            start,
            cache: file.0.cache.clone(),
            flags: file.0.flags,
            offset_page: file.0.offset_page,
            handle: AtomicUsize::new(0),
        });
        inner.register_listener(aspace);
        Some(Self::File(FileBackend(inner)))
    }
}
