// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::sync::Arc;
use core::{fmt, mem, ops::DerefMut};

use axerrno::{AxError, AxResult, ax_bail};
use axhal::{
    mem::phys_to_virt,
    paging::{MappingFlags, PageTable},
    trap::PageFaultFlags,
};
use axsync::Mutex;
use memory_addr::{
    MemoryAddr, PAGE_SIZE_4K, PageIter4K, PhysAddr, VirtAddr, VirtAddrRange, is_aligned_4k,
};
use memory_set::{MemoryArea, MemorySet};

mod backend;

/// Upper bound of writable private memory copied eagerly on fork instead of
/// leaving it copy-on-write, avoiding later fault and TLB-flush costs.
const CLONE_EAGER_COPY_BYTES: usize = 64 * 1024;

pub use self::backend::*;

/// The virtual memory address space.
pub struct AddrSpace {
    va_range: VirtAddrRange,
    areas: MemorySet<Backend>,
    pt: PageTable,
    /// Next upper bound for sequential top-down anonymous mappings.
    mmap_top_hint: Option<VirtAddr>,
    /// Adaptive fault window for consecutive anonymous first writes.
    anon_fault_window: AnonFaultWindow,
}

/// Copies the kernel half into a newly created address space that has never
/// been activated on a CPU.
///
/// Such a page table cannot have cached translations, so the cursor's TLB
/// flush is skipped.
#[cfg(not(any(target_arch = "aarch64", target_arch = "loongarch64")))]
pub fn copy_from_kernel_inactive(aspace: &mut AddrSpace) -> AxResult<()> {
    let kspace = axmm::kernel_aspace().lock();
    let mut pt = aspace.page_table_mut().cursor();
    pt.copy_from(kspace.page_table(), kspace.base(), kspace.size());
    mem::forget(pt);
    Ok(())
}

/// ARMv8 and LoongArch64 use separate user page tables and need no kernel copy.
#[cfg(any(target_arch = "aarch64", target_arch = "loongarch64"))]
pub fn copy_from_kernel_inactive(_aspace: &mut AddrSpace) -> AxResult<()> {
    Ok(())
}

impl AddrSpace {
    /// Returns the address space base.
    pub const fn base(&self) -> VirtAddr {
        self.va_range.start
    }

    /// Returns the address space end.
    pub const fn end(&self) -> VirtAddr {
        self.va_range.end
    }

    /// Returns the address space size.
    pub fn size(&self) -> usize {
        self.va_range.size()
    }

    /// Returns the reference to the inner page table.
    pub const fn page_table(&self) -> &PageTable {
        &self.pt
    }

    /// Returns a mutable reference to the inner page table.
    pub const fn page_table_mut(&mut self) -> &mut PageTable {
        &mut self.pt
    }

    /// Returns the root physical address of the inner page table.
    pub const fn page_table_root(&self) -> PhysAddr {
        self.pt.root_paddr()
    }

    /// Checks if the address space contains the given address range.
    pub fn contains_range(&self, start: VirtAddr, size: usize) -> bool {
        self.va_range.contains(start) && (self.va_range.end - start) >= size
    }

    /// Creates a new empty address space.
    pub fn new_empty(base: VirtAddr, size: usize) -> AxResult<Self> {
        Ok(Self {
            va_range: VirtAddrRange::from_start_size(base, size),
            areas: MemorySet::new(),
            pt: PageTable::try_new().map_err(|_| AxError::NoMemory)?,
            mmap_top_hint: None,
            anon_fault_window: AnonFaultWindow::new(),
        })
    }

    fn validate_region(&self, start: VirtAddr, size: usize) -> AxResult {
        if !self.contains_range(start, size) {
            ax_bail!(NoMemory, "address out of range");
        }
        if !start.is_aligned_4k() || !is_aligned_4k(size) {
            ax_bail!(InvalidInput, "address is not aligned");
        }
        Ok(())
    }

    /// Finds a free area that can accommodate the given size.
    ///
    /// The search starts from the given hint address, and the area should be
    /// within the given limit range.
    ///
    /// Returns the start address of the free area. Returns None if no such area
    /// is found.
    pub fn find_free_area(
        &self,
        hint: VirtAddr,
        size: usize,
        limit: VirtAddrRange,
        align: usize,
    ) -> Option<VirtAddr> {
        self.areas.find_free_area(hint, size, limit, align)
    }

    pub fn find_free_area_topdown(
        &self,
        size: usize,
        limit: VirtAddrRange,
        align: usize,
    ) -> Option<VirtAddr> {
        let upper = self
            .mmap_top_hint
            .unwrap_or(limit.end)
            .min(limit.end)
            .max(limit.start);
        let found =
            self.areas
                .find_free_area_topdown(size, VirtAddrRange::new(limit.start, upper), align);
        found.or_else(|| self.areas.find_free_area_topdown(size, limit, align))
    }

    pub fn set_mmap_top_hint(&mut self, hint: Option<VirtAddr>) {
        self.mmap_top_hint = hint;
    }

    pub fn find_area(&self, vaddr: VirtAddr) -> Option<&MemoryArea<Backend>> {
        self.areas.find(vaddr)
    }

    /// Add a new linear mapping.
    ///
    /// See [`Backend`] for more details about the mapping backends.
    ///
    /// The `flags` parameter indicates the mapping permissions and attributes.
    ///
    /// Returns an error if the address range is out of the address space or not
    /// aligned.
    pub fn map_linear(
        &mut self,
        start_vaddr: VirtAddr,
        start_paddr: PhysAddr,
        size: usize,
        flags: MappingFlags,
    ) -> AxResult {
        self.validate_region(start_vaddr, size)?;

        if !start_paddr.is_aligned_4k() {
            ax_bail!(InvalidInput, "address is not aligned");
        }

        let offset = start_vaddr.as_usize() as isize - start_paddr.as_usize() as isize;
        let area = MemoryArea::new(start_vaddr, size, flags, Backend::new_linear(offset));
        self.areas.map(area, &mut self.pt, false)?;
        Ok(())
    }

    pub fn map(
        &mut self,
        start: VirtAddr,
        size: usize,
        flags: MappingFlags,
        populate: bool,
        backend: Backend,
    ) -> AxResult {
        self.validate_region(start, size)?;

        let area = MemoryArea::new(start, size, flags, backend);
        self.areas.map(area, &mut self.pt, false)?;
        if populate {
            self.populate_area(start, size, flags)?;
        }
        Ok(())
    }

    /// Maps a contiguous program-break heap extension, extending a compatible
    /// heap predecessor in place so repeated `brk` growth does not fragment
    /// the VMA map. Mappings outside the heap and successor mappings are never
    /// merged.
    pub fn map_heap_extend(
        &mut self,
        start: VirtAddr,
        size: usize,
        flags: MappingFlags,
        backend: Backend,
    ) -> AxResult {
        self.validate_region(start, size)?;

        let area = MemoryArea::new(start, size, flags, backend);
        self.areas.map_extend_prev(
            area,
            &mut self.pt,
            VirtAddr::from(crate::config::USER_HEAP_BASE),
        )?;
        Ok(())
    }

    /// Populates the area with physical frames, returning false if the area
    /// contains unmapped area.
    pub fn populate_area(
        &mut self,
        mut start: VirtAddr,
        size: usize,
        access_flags: MappingFlags,
    ) -> AxResult {
        self.validate_region(start, size)?;
        let end = start + size;

        let mut modify = self.pt.cursor();
        while let Some(area) = self.areas.find(start) {
            let range = VirtAddrRange::new(start, area.end().min(end));
            area.backend()
                .populate(range, area.flags(), access_flags, &mut modify)?;
            start = area.end();
            assert!(start.is_aligned_4k());
            if start >= end {
                break;
            }
        }

        if start < end {
            // If the area is not fully mapped, we return ENOMEM.
            ax_bail!(NoMemory);
        }

        Ok(())
    }

    /// Removes mappings within the specified virtual address range.
    ///
    /// Returns an error if the address range is out of the address space or not
    /// aligned.
    pub fn unmap(&mut self, start: VirtAddr, size: usize) -> AxResult {
        self.validate_region(start, size)?;

        self.areas.unmap(start, size, &mut self.pt)?;
        self.mmap_top_hint = None;
        Ok(())
    }

    /// To process data in this area with the given function.
    ///
    /// Now it supports reading and writing data in the given interval.
    fn process_area_data<F>(&self, start: VirtAddr, size: usize, mut f: F) -> AxResult
    where
        F: FnMut(VirtAddr, usize, usize),
    {
        if !self.contains_range(start, size) {
            ax_bail!(InvalidInput, "address out of range");
        }
        let mut cnt = 0;
        // If start is aligned to 4K, start_align_down will be equal to start_align_up.
        let end_align_up = (start + size).align_up_4k();
        for vaddr in PageIter4K::new(start.align_down_4k(), end_align_up)
            .expect("Failed to create page iterator")
        {
            let (mut paddr, ..) = self.pt.query(vaddr).map_err(|_| AxError::BadAddress)?;

            let mut copy_size = (size - cnt).min(PAGE_SIZE_4K);

            if copy_size == 0 {
                break;
            }
            if vaddr == start.align_down_4k() && start.align_offset_4k() != 0 {
                let align_offset = start.align_offset_4k();
                copy_size = copy_size.min(PAGE_SIZE_4K - align_offset);
                paddr += align_offset;
            }
            f(phys_to_virt(paddr), cnt, copy_size);
            cnt += copy_size;
        }
        Ok(())
    }

    /// To read data from the address space.
    ///
    /// # Arguments
    ///
    /// * `start` - The start virtual address to read.
    /// * `buf` - The buffer to store the data.
    pub fn read(&self, start: VirtAddr, buf: &mut [u8]) -> AxResult {
        self.process_area_data(start, buf.len(), |src, offset, read_size| unsafe {
            core::ptr::copy_nonoverlapping(src.as_ptr(), buf.as_mut_ptr().add(offset), read_size);
        })
    }

    /// To write data to the address space.
    ///
    /// # Arguments
    ///
    /// * `start_vaddr` - The start virtual address to write.
    /// * `buf` - The buffer to write to the address space.
    pub fn write(&self, start: VirtAddr, buf: &[u8]) -> AxResult {
        self.process_area_data(start, buf.len(), |dst, offset, write_size| unsafe {
            core::ptr::copy_nonoverlapping(buf.as_ptr().add(offset), dst.as_mut_ptr(), write_size);
        })
    }

    /// Updates mapping within the specified virtual address range.
    ///
    /// Returns an error if the address range is out of the address space or not
    /// aligned.
    pub fn protect(&mut self, start: VirtAddr, size: usize, flags: MappingFlags) -> AxResult {
        self.validate_region(start, size)?;

        let end = start + size;
        for area in self.areas.iter() {
            if area.start() >= end {
                break;
            }
            if area.end() <= start {
                continue;
            }
            area.backend().check_protect(flags)?;
        }

        self.areas
            .protect(start, size, |_| Some(flags), &mut self.pt)?;

        Ok(())
    }

    /// Removes all mappings in the address space.
    pub fn clear(&mut self) {
        // Detach the areas and unmap them through one cursor so the whole
        // teardown shares a single TLB flush.
        let areas = mem::replace(&mut self.areas, MemorySet::new());
        let root = self.pt.root_paddr();
        let mut pt = self.pt.cursor();
        for area in areas.iter() {
            if let Err(err) = area.backend().unmap(area.va_range(), &mut pt) {
                crate::taint::mark_warning();
                warn!("Failed to unmap area {:?}: {err:?}", area.va_range());
            }
        }
        // Only the active user page table can have cached translations. Other
        // address spaces are flushed when a context switch activates them.
        if axhal::asm::read_user_page_table() == root {
            pt.flush();
        }
        mem::forget(pt);
    }

    /// Checks whether an access to the specified memory region is valid.
    ///
    /// Returns `true` if the memory region given by `range` is all mapped and
    /// has proper permission flags (i.e. containing `access_flags`).
    pub fn can_access_range(
        &self,
        start: VirtAddr,
        size: usize,
        access_flags: MappingFlags,
    ) -> bool {
        let Some(mut range) = VirtAddrRange::try_from_start_size(start, size) else {
            return false;
        };
        for area in self.areas.iter() {
            if area.end() <= range.start {
                continue;
            }
            if area.start() > range.start {
                return false;
            }

            // This area overlaps with the memory region
            if !area.flags().contains(access_flags) {
                return false;
            }

            range.start = area.end();
            if range.is_empty() {
                return true;
            }
        }

        false
    }

    /// Handles a page fault at the given address.
    ///
    /// `access_flags` indicates the access type that caused the page fault.
    ///
    /// Returns `true` if the page fault is handled successfully (not a real
    /// fault).
    pub fn handle_page_fault(&mut self, vaddr: VirtAddr, access_flags: PageFaultFlags) -> bool {
        if !self.va_range.contains(vaddr) {
            return false;
        }
        if let Some(area) = self.areas.find(vaddr) {
            let flags = area.flags();
            if flags.contains(access_flags) {
                let populate_result = area.backend().populate_fault(
                    vaddr,
                    flags,
                    access_flags,
                    area.va_range(),
                    &mut self.anon_fault_window,
                    &mut self.pt.cursor(),
                );
                return match populate_result {
                    Ok((n, callback)) => {
                        if let Some(cb) = callback {
                            cb(self);
                        }
                        if n == 0 {
                            warn!("No pages populated for {vaddr:?} ({flags:?})");
                            false
                        } else {
                            true
                        }
                    }
                    Err(err) => {
                        warn!("Failed to populate pages for {vaddr:?} ({flags:?}): {err}");
                        false
                    }
                };
            }
        }
        false
    }

    /// Attempts to clone the current address space into a new one.
    ///
    /// This method creates a new empty address space with the same base and
    /// size, then iterates over all memory areas in the original address
    /// space to copy or share their mappings into the new one.
    pub fn try_clone(&mut self) -> AxResult<Arc<Mutex<Self>>> {
        let new_aspace = Arc::new(Mutex::new(Self::new_empty(self.base(), self.size())?));
        let new_aspace_clone = new_aspace.clone();

        let mut guard = new_aspace.lock();

        let mut self_modify = self.pt.cursor();
        let mut copy_budget = CLONE_EAGER_COPY_BYTES;
        for area in self.areas.iter() {
            let new_backend = {
                let mut new_pt = guard.pt.cursor();
                let new_backend = area.backend().clone_map(
                    area.va_range(),
                    area.flags(),
                    &mut self_modify,
                    &mut new_pt,
                    &new_aspace_clone,
                    &mut copy_budget,
                )?;
                // The new address space has never been active, so no CPU can
                // have cached a translation for it. Skip the cursor's TLB flush.
                mem::forget(new_pt);
                new_backend
            };

            let new_area = MemoryArea::new(area.start(), area.size(), area.flags(), new_backend);
            let aspace = guard.deref_mut();
            aspace.areas.map(new_area, &mut aspace.pt, false)?;
        }
        drop(guard);

        Ok(new_aspace)
    }

    /// Drops resident page-table mappings in a fully mapped range for
    /// `MADV_DONTNEED`, allowing eligible backends to repopulate on next access.
    pub fn madvise_dontneed(&mut self, start: VirtAddr, size: usize) -> AxResult<()> {
        if size == 0 {
            return Ok(());
        }
        let end = start.checked_add(size).ok_or(AxError::NoMemory)?;
        if !self.va_range.contains(start) || end > self.va_range.end {
            return Err(AxError::NoMemory);
        }

        // Validate full coverage before dropping any mappings.
        let mut cursor = start;
        for area in self.areas.iter() {
            let area_start = area.start();
            let area_end = area.end();
            if area_end <= start {
                continue;
            }
            if area_start >= end {
                break;
            }
            if area_start > cursor {
                return Err(AxError::NoMemory);
            }
            cursor = cursor.max(area_end.min(end));
            if cursor >= end {
                break;
            }
        }
        if cursor < end {
            return Err(AxError::NoMemory);
        }

        let areas = &self.areas;
        let mut pt = self.pt.cursor();
        for area in areas.iter() {
            let drop_start = area.start().max(start);
            let drop_end = area.end().min(end);
            if drop_start >= drop_end {
                continue;
            }
            if matches!(area.backend(), Backend::Cow(_) | Backend::File(_)) {
                area.backend()
                    .unmap(VirtAddrRange::new(drop_start, drop_end), &mut pt)?;
            }
        }
        Ok(())
    }

    /// Returns an iterator over the memory areas.
    ///
    /// This is required for `procfs` to generate `/proc/pid/maps`.
    /// Exposing internal state for system introspection is a standard practice.
    pub fn areas(&self) -> impl Iterator<Item = &MemoryArea<Backend>> {
        self.areas.iter()
    }
}

impl fmt::Debug for AddrSpace {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("AddrSpace")
            .field("va_range", &self.va_range)
            .field("page_table_root", &self.pt.root_paddr())
            .field("areas", &self.areas)
            .finish()
    }
}

impl Drop for AddrSpace {
    fn drop(&mut self) {
        self.clear();
    }
}
