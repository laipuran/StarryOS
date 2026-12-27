// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
//! Memory mapping backends.
use alloc::{boxed::Box, sync::Arc};

use axalloc::{UsageKind, global_allocator};
use axerrno::{AxError, AxResult};
use axhal::{
    mem::{phys_to_virt, virt_to_phys},
    paging::{MappingFlags, PageSize, PageTable, PageTableCursor},
};
use axsync::Mutex;
use enum_dispatch::enum_dispatch;
use memory_addr::{DynPageIter, MemoryAddr, PAGE_SIZE_4K, PhysAddr, VirtAddr, VirtAddrRange};
use memory_set::MappingBackend;

mod cow;
mod file;
mod linear;
mod shared;

pub use self::shared::SharedPages;
use super::AddrSpace;

pub(crate) fn zc_pin_frames(frames: &[PhysAddr]) -> bool {
    cow::zc_pin_frames(frames)
}

pub(crate) fn zc_release_frames(frames: &[PhysAddr]) {
    for chunk in frames.chunks(64) {
        cow::zc_release_frames(chunk);
    }
}

fn divide_page(size: usize, page_size: PageSize) -> usize {
    assert!(page_size.is_aligned(size), "unaligned");
    size >> (page_size as usize).trailing_zeros()
}

fn alloc_frame(zeroed: bool, size: PageSize) -> AxResult<PhysAddr> {
    let page_size = size as usize;
    let num_pages = page_size / PAGE_SIZE_4K;
    let vaddr =
        VirtAddr::from(global_allocator().alloc_pages(num_pages, page_size, UsageKind::VirtMem)?);
    if zeroed {
        unsafe { core::ptr::write_bytes(vaddr.as_mut_ptr(), 0, page_size) };
    }
    let paddr = virt_to_phys(vaddr);

    Ok(paddr)
}

fn dealloc_frame(frame: PhysAddr, align: PageSize) {
    let vaddr = phys_to_virt(frame);
    let page_size: usize = align.into();
    let num_pages = page_size / PAGE_SIZE_4K;
    global_allocator().dealloc_pages(vaddr.as_usize(), num_pages, UsageKind::VirtMem);
}

fn pages_in(range: VirtAddrRange, align: PageSize) -> AxResult<DynPageIter<VirtAddr>> {
    DynPageIter::new(range.start, range.end, align as usize).ok_or(AxError::InvalidInput)
}

type PopulateCallback = Box<dyn FnOnce(&mut AddrSpace)>;

#[enum_dispatch]
pub trait BackendOps {
    /// Returns the page size of the backend.
    fn page_size(&self) -> PageSize;

    /// Map a memory region.
    fn map(&self, range: VirtAddrRange, flags: MappingFlags, pt: &mut PageTableCursor) -> AxResult;

    /// Unmap a memory region.
    fn unmap(&self, range: VirtAddrRange, pt: &mut PageTableCursor) -> AxResult;

    /// Called before a memory region is protected.
    fn on_protect(
        &self,
        _range: VirtAddrRange,
        _new_flags: MappingFlags,
        _pt: &mut PageTableCursor,
    ) -> AxResult {
        Ok(())
    }

    /// Populate a memory region and return how many pages now satisfy
    /// `access_flags`.
    ///
    /// If another thread has already mapped the page with sufficient permissions,
    /// treat it as populated.
    fn populate(
        &self,
        _range: VirtAddrRange,
        _flags: MappingFlags,
        _access_flags: MappingFlags,
        _pt: &mut PageTableCursor,
    ) -> AxResult<(usize, Option<PopulateCallback>)> {
        Ok((0, None))
    }

    /// Duplicates this mapping for use in a different page table.
    ///
    /// This differs from `clone`, which is designed for splitting a mapping
    /// within the same table.
    ///
    /// [`BackendOps::map`] will be latter called to the returned backend.
    fn clone_map(
        &self,
        range: VirtAddrRange,
        flags: MappingFlags,
        old_pt: &mut PageTableCursor,
        new_pt: &mut PageTableCursor,
        new_aspace: &Arc<Mutex<AddrSpace>>,
        copy_budget: &mut usize,
    ) -> AxResult<Backend>;
}

/// A unified enum type for different memory mapping backends.
#[derive(Clone)]
#[enum_dispatch(BackendOps)]
pub enum Backend {
    Linear(linear::LinearBackend),
    Cow(cow::CowBackend),
    Shared(shared::SharedBackend),
    File(file::FileBackend),
}

/// Adaptive fault-window state for consecutive private anonymous writes.
#[derive(Clone, Copy)]
pub(crate) struct AnonFaultWindow {
    pub(super) next: Option<VirtAddr>,
    pub(super) run: u32,
    pub(super) window: usize,
}

impl AnonFaultWindow {
    pub(crate) const fn new() -> Self {
        Self {
            next: None,
            run: 0,
            window: 1,
        }
    }
}

impl Backend {
    /// Checks whether the backend allows changing the mapping to `flags`.
    pub(crate) fn check_protect(&self, flags: MappingFlags) -> AxResult<()> {
        match self {
            Self::File(file) => file.check_flags(flags),
            Self::Shared(shared) => shared.check_protect(flags),
            _ => Ok(()),
        }
    }

    /// Populates the page faulting at `vaddr`, optionally mapping a window of
    /// already-cached neighbouring pages for file-backed mappings.
    pub(crate) fn populate_fault(
        &self,
        vaddr: VirtAddr,
        flags: MappingFlags,
        access_flags: MappingFlags,
        area_range: VirtAddrRange,
        window: &mut AnonFaultWindow,
        pt: &mut PageTableCursor,
    ) -> AxResult<(usize, Option<PopulateCallback>)> {
        match self {
            Self::File(file) => file.populate_fault(vaddr, flags, access_flags, area_range, pt),
            Self::Cow(cow) if cow.anonymous_size().is_some() => {
                cow.populate_fault(vaddr, flags, access_flags, area_range, window, pt)
            }
            _ => {
                let page_size = BackendOps::page_size(self);
                BackendOps::populate(
                    self,
                    VirtAddrRange::from_start_size(vaddr.align_down(page_size), page_size as _),
                    flags,
                    access_flags,
                    pt,
                )
            }
        }
    }
}

impl MappingBackend for Backend {
    type Addr = VirtAddr;
    type Flags = MappingFlags;
    type PageTable = PageTable;

    fn map(&self, start: VirtAddr, size: usize, flags: MappingFlags, pt: &mut PageTable) -> bool {
        let range = VirtAddrRange::from_start_size(start, size);
        if let Err(err) = BackendOps::map(self, range, flags, &mut pt.cursor()) {
            warn!("Failed to map area: {err:?}");
            false
        } else {
            true
        }
    }

    fn unmap(&self, start: VirtAddr, size: usize, pt: &mut PageTable) -> bool {
        let range = VirtAddrRange::from_start_size(start, size);
        if let Err(err) = BackendOps::unmap(self, range, &mut pt.cursor()) {
            crate::taint::mark_warning();
            warn!("Failed to unmap area: {err:?}");
            false
        } else {
            true
        }
    }

    fn protect(
        &self,
        start: Self::Addr,
        size: usize,
        new_flags: Self::Flags,
        pt: &mut Self::PageTable,
    ) -> bool {
        let range = VirtAddrRange::from_start_size(start, size);
        let mut cursor = pt.cursor();
        if let Err(err) = BackendOps::on_protect(self, range, new_flags, &mut cursor) {
            warn!("Failed to protect area: {err:?}");
            return false;
        }
        // A freshly reserved mapping (e.g. a large thread stack before its
        // first fault) has no populated page-table leaves. The generic
        // page-by-page protect path would still walk every 4 KiB slot in the
        // range, so skip it when the range contains no leaf entries at all.
        // Any non-empty range keeps the generic path untouched.
        if cursor.next_leaf(start, range.end).is_none() {
            return true;
        }
        cursor.protect_region(start, size, new_flags).is_ok()
    }

    fn can_merge(&self, other: &Self, flags: MappingFlags, other_flags: MappingFlags) -> bool {
        if flags != other_flags {
            return false;
        }
        match (self, other) {
            (Self::Cow(a), Self::Cow(b)) => {
                a.anonymous_size().is_some() && a.anonymous_size() == b.anonymous_size()
            }
            _ => false,
        }
    }
}
