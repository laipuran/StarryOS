use alloc::{sync::Arc, vec, vec::Vec};
use core::slice;

use axerrno::{AxError, AxResult};
use axfs::FileBackend;
use axhal::{
    mem::phys_to_virt,
    paging::{MappingFlags, PageSize, PageTableCursor, PagingError},
};
use axsync::Mutex;
use kspin::SpinNoIrq;
use memory_addr::{PhysAddr, VirtAddr, VirtAddrRange};

use super::{
    AddrSpace, Backend, BackendOps, PopulateCallback, alloc_frame, dealloc_frame, pages_in,
};

const EMPTY_KEY: usize = usize::MAX;
const TOMBSTONE_KEY: usize = usize::MAX - 1;

#[derive(Clone, Copy)]
struct FrameEntry {
    key: usize,
    count: usize,
}

impl FrameEntry {
    const EMPTY: Self = Self {
        key: EMPTY_KEY,
        count: 0,
    };
}

/// Open-addressed frame reference-count table.
///
/// Every operation runs under the [`FRAME_TABLE`] lock, so counts live inline
/// instead of in a separately allocated lock per frame.
struct FrameTable {
    slots: Vec<FrameEntry>,
    len: usize,
    tombstones: usize,
}

impl FrameTable {
    const fn new() -> Self {
        Self {
            slots: Vec::new(),
            len: 0,
            tombstones: 0,
        }
    }

    #[inline]
    fn index_for(key: usize, mask: usize) -> usize {
        let hash = (key >> 12).wrapping_mul(0x9e37_79b9_7f4a_7c15usize);
        (hash ^ (hash >> 32)) & mask
    }

    fn rehash(&mut self, capacity: usize) {
        let mut slots = vec![FrameEntry::EMPTY; capacity];
        let mask = capacity - 1;
        for entry in self.slots.iter().copied() {
            if entry.key < TOMBSTONE_KEY {
                let mut i = Self::index_for(entry.key, mask);
                while slots[i].key != EMPTY_KEY {
                    i = (i + 1) & mask;
                }
                slots[i] = entry;
            }
        }
        self.slots = slots;
        self.tombstones = 0;
    }

    fn ensure_insert_capacity(&mut self) {
        let capacity = self.slots.len();
        if capacity == 0 || (self.len + self.tombstones + 1) * 10 >= capacity * 7 {
            let next = (self.len + 1).next_power_of_two() * 2;
            self.rehash(next.max(64));
        }
    }

    fn find_index(&self, key: usize) -> Option<usize> {
        if self.slots.is_empty() {
            return None;
        }
        let mask = self.slots.len() - 1;
        let mut i = Self::index_for(key, mask);
        loop {
            let entry = &self.slots[i];
            if entry.key == key {
                return Some(i);
            }
            if entry.key == EMPTY_KEY {
                return None;
            }
            i = (i + 1) & mask;
        }
    }

    fn get_mut(&mut self, key: usize) -> Option<&mut usize> {
        let i = self.find_index(key)?;
        Some(&mut self.slots[i].count)
    }

    fn init_frame(&mut self, paddr: PhysAddr) {
        let key = paddr.as_usize();
        self.ensure_insert_capacity();
        let mask = self.slots.len() - 1;
        let mut i = Self::index_for(key, mask);
        let mut first_tombstone = None;
        loop {
            let entry = self.slots[i];
            if entry.key == key {
                panic!("initializing already referenced frame");
            }
            if entry.key == EMPTY_KEY {
                let slot = first_tombstone.unwrap_or(i);
                if first_tombstone.is_some() {
                    self.tombstones -= 1;
                }
                self.slots[slot] = FrameEntry { key, count: 1 };
                self.len += 1;
                return;
            }
            if entry.key == TOMBSTONE_KEY && first_tombstone.is_none() {
                first_tombstone = Some(i);
            }
            i = (i + 1) & mask;
        }
    }

    fn inc_frame(&mut self, paddr: PhysAddr) -> AxResult<()> {
        let count = self.get_mut(paddr.as_usize()).ok_or(AxError::BadAddress)?;
        assert!(*count > 0, "referencing unreferenced frame");
        *count = count.checked_add(1).ok_or(AxError::NoMemory)?;
        Ok(())
    }

    /// Returns `true` when the frame lost its last reference.
    fn release_frame(&mut self, paddr: PhysAddr) -> AxResult<bool> {
        let i = self
            .find_index(paddr.as_usize())
            .ok_or(AxError::BadAddress)?;
        let entry = &mut self.slots[i];
        assert!(entry.count > 0, "dropping unreferenced frame");
        entry.count -= 1;
        if entry.count != 0 {
            return Ok(false);
        }
        entry.key = TOMBSTONE_KEY;
        entry.count = 0;
        self.len -= 1;
        self.tombstones += 1;
        Ok(true)
    }
}

static FRAME_TABLE: SpinNoIrq<FrameTable> = SpinNoIrq::new(FrameTable::new());

/// Copy-on-write mapping backend.
///
/// This corresponds to the `MAP_PRIVATE` flag.
#[derive(Clone)]
pub struct CowBackend {
    start: VirtAddr,
    size: PageSize,
    file: Option<(FileBackend, u64, Option<u64>)>,
}

impl CowBackend {
    pub(crate) fn anonymous_size(&self) -> Option<PageSize> {
        self.file.is_none().then_some(self.size)
    }

    fn alloc_new_frame(&self, zeroed: bool) -> AxResult<PhysAddr> {
        let frame = alloc_frame(zeroed, self.size)?;
        FRAME_TABLE.lock().init_frame(frame);
        Ok(frame)
    }

    fn release_unused_frame(&self, frame: PhysAddr) {
        match FRAME_TABLE.lock().release_frame(frame) {
            Ok(true) => dealloc_frame(frame, self.size),
            Ok(false) => {}
            Err(err) => warn!("Failed to release unused frame {frame:?}: {err:?}"),
        }
    }

    fn alloc_new_at(
        &self,
        vaddr: VirtAddr,
        flags: MappingFlags,
        pt: &mut PageTableCursor,
    ) -> AxResult {
        let frame = self.alloc_new_frame(true)?;

        if let Some((file, file_start, file_end)) = &self.file {
            let buf = unsafe {
                slice::from_raw_parts_mut(phys_to_virt(frame).as_mut_ptr(), self.size as _)
            };
            // vaddr can be smaller than self.start (at most 1 page) due to
            // non-aligned mappings, we need to keep the gap clean.
            let start = self.start.as_usize().saturating_sub(vaddr.as_usize());
            assert!(start < self.size as _);

            let file_start =
                *file_start + vaddr.as_usize().saturating_sub(self.start.as_usize()) as u64;
            let max_read = file_end
                .map_or(u64::MAX, |end| end.saturating_sub(file_start))
                .min((buf.len() - start) as u64) as usize;

            if let Err(err) = file.read_at(&mut &mut buf[start..start + max_read], file_start) {
                self.release_unused_frame(frame);
                return Err(err);
            }
        }
        if let Err(err) = pt.map(vaddr, frame, self.size, flags) {
            self.release_unused_frame(frame);
            return Err(err.into());
        }
        Ok(())
    }

    fn handle_cow_fault(
        &self,
        vaddr: VirtAddr,
        paddr: PhysAddr,
        flags: MappingFlags,
        pt: &mut PageTableCursor,
    ) -> AxResult {
        let shared = {
            let mut frame_table = FRAME_TABLE.lock();
            let count = frame_table
                .get_mut(paddr.as_usize())
                .ok_or(AxError::BadAddress)?;
            assert!(*count > 0, "invalid frame reference count");
            *count > 1
        };
        if !shared {
            // Only one reference, just upgrade the permissions.
            pt.protect(vaddr, flags)?;
            return Ok(());
        }

        // Multiple references, need to copy the frame.
        let new_frame = self.alloc_new_frame(false)?;
        unsafe {
            core::ptr::copy_nonoverlapping(
                phys_to_virt(paddr).as_ptr(),
                phys_to_virt(new_frame).as_mut_ptr(),
                self.size as _,
            );
        }
        if let Err(err) = pt.remap(vaddr, new_frame, flags) {
            self.release_unused_frame(new_frame);
            return Err(err.into());
        }
        match FRAME_TABLE.lock().release_frame(paddr) {
            Ok(true) => dealloc_frame(paddr, self.size),
            Ok(false) => {}
            Err(err) => warn!("Failed to release COW frame {paddr:?}: {err:?}"),
        }

        Ok(())
    }
}

impl BackendOps for CowBackend {
    fn page_size(&self) -> PageSize {
        self.size
    }

    fn map(
        &self,
        range: VirtAddrRange,
        flags: MappingFlags,
        _pt: &mut PageTableCursor,
    ) -> AxResult {
        debug!("Cow::map: {range:?} {flags:?}",);
        Ok(())
    }

    fn unmap(&self, range: VirtAddrRange, pt: &mut PageTableCursor) -> AxResult {
        debug!("Cow::unmap: {range:?}");
        let step = self.size as usize;
        let mut next = range.start;
        while next < range.end {
            match pt.unmap(next) {
                Ok((frame, _flags, page_size)) => {
                    assert_eq!(page_size, self.size);
                    if FRAME_TABLE.lock().release_frame(frame)? {
                        dealloc_frame(frame, self.size);
                    }
                    next += step;
                }
                Err(_) => {
                    // Sparse holes skip unmapped page-table subtrees.
                    let Some(addr) = pt.next_leaf(next, range.end) else {
                        break;
                    };
                    if addr != next
                        && let Ok((frame, _flags, page_size)) = pt.unmap(addr)
                    {
                        assert_eq!(page_size, self.size);
                        if FRAME_TABLE.lock().release_frame(frame)? {
                            dealloc_frame(frame, self.size);
                        }
                    }
                    next = addr + step;
                }
            }
        }
        Ok(())
    }

    fn populate(
        &self,
        range: VirtAddrRange,
        flags: MappingFlags,
        access_flags: MappingFlags,
        pt: &mut PageTableCursor,
    ) -> AxResult<(usize, Option<PopulateCallback>)> {
        let mut pages = 0;
        for addr in pages_in(range, self.size)? {
            match pt.query(addr) {
                Ok((paddr, page_flags, page_size)) => {
                    assert_eq!(self.size, page_size);
                    if access_flags.contains(MappingFlags::WRITE)
                        && !page_flags.contains(MappingFlags::WRITE)
                    {
                        self.handle_cow_fault(addr, paddr, flags, pt)?;
                        pages += 1;
                    } else if page_flags.contains(access_flags) {
                        pages += 1;
                    }
                }
                // If the page is not mapped, try map it.
                Err(PagingError::NotMapped) => {
                    self.alloc_new_at(addr, flags, pt)?;
                    pages += 1;
                }
                Err(_) => return Err(AxError::BadAddress),
            }
        }
        Ok((pages, None))
    }

    fn clone_map(
        &self,
        range: VirtAddrRange,
        flags: MappingFlags,
        old_pt: &mut PageTableCursor,
        new_pt: &mut PageTableCursor,
        _new_aspace: &Arc<Mutex<AddrSpace>>,
        copy_budget: &mut usize,
    ) -> AxResult<Backend> {
        let cow_flags = flags - MappingFlags::WRITE;
        let step = self.size as usize;
        let mut mapped_end = range.start;
        let mut next = range.start;
        let result = (|| -> AxResult<()> {
            while next < range.end {
                let (vaddr, paddr, page_flags, page_size) = match old_pt.query(next) {
                    Ok((paddr, page_flags, page_size)) => (next, paddr, page_flags, page_size),
                    Err(_) => {
                        // Sparse holes skip unmapped page-table subtrees.
                        let Some(addr) = old_pt.next_leaf(next, range.end) else {
                            break;
                        };
                        let entry = if addr == next {
                            None
                        } else {
                            match old_pt.query(addr) {
                                Ok(entry) => Some(entry),
                                // Non-present leaves (e.g. PROT_NONE) are skipped.
                                Err(PagingError::NotMapped) => None,
                                Err(_) => return Err(AxError::BadAddress),
                            }
                        };
                        match entry {
                            Some((paddr, page_flags, page_size)) => {
                                (addr, paddr, page_flags, page_size)
                            }
                            None => {
                                next = addr + step;
                                continue;
                            }
                        }
                    }
                };
                assert_eq!(page_size, self.size);

                // For a small amount of writable private memory, giving the
                // child its own frame up front avoids repeated COW faults and
                // TLB flushes on both sides while bounding the copy per fork.
                let bytes = self.size as usize;
                if flags.contains(MappingFlags::WRITE) && *copy_budget >= bytes {
                    let new_frame = self.alloc_new_frame(false)?;
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            phys_to_virt(paddr).as_ptr(),
                            phys_to_virt(new_frame).as_mut_ptr(),
                            bytes,
                        );
                    }
                    if let Err(err) = new_pt.map(vaddr, new_frame, self.size, flags) {
                        self.release_unused_frame(new_frame);
                        return Err(err.into());
                    }
                    *copy_budget -= bytes;
                    mapped_end = vaddr + step;
                    next = vaddr + step;
                    continue;
                }

                new_pt.map(vaddr, paddr, self.size, cow_flags)?;
                // Read-only pages and pages shared by an earlier fork already
                // have the right permissions. Avoid a TLB flush in that case.
                if page_flags != cow_flags
                    && let Err(err) = old_pt.protect(vaddr, cow_flags)
                {
                    let _ = new_pt.unmap(vaddr);
                    return Err(err.into());
                }
                // The source address space owns a reference throughout the clone,
                // so incrementing after the PTE update cannot race with its free.
                if let Err(err) = FRAME_TABLE.lock().inc_frame(paddr) {
                    let _ = new_pt.unmap(vaddr);
                    return Err(err);
                }
                mapped_end = vaddr + step;
                next = vaddr + step;
            }
            Ok(())
        })();

        if let Err(err) = result {
            if mapped_end > range.start {
                let _ = self.unmap(VirtAddrRange::new(range.start, mapped_end), new_pt);
            }
            return Err(err);
        }

        Ok(Backend::Cow(self.clone()))
    }
}

/// Pin a batch of already-COW-tracked 4 KiB frames under one table lock.
/// Roll back increments if any frame is not tracked.
pub(super) fn zc_pin_frames(frames: &[PhysAddr]) -> bool {
    let mut table = FRAME_TABLE.lock();
    for (i, &paddr) in frames.iter().enumerate() {
        if table.inc_frame(paddr).is_err() {
            for &prev in &frames[..i] {
                let _ = table.release_frame(prev);
            }
            return false;
        }
    }
    true
}

/// Drop pinned references to a batch of 4 KiB frames. Freed frames are
/// returned to the allocator after releasing the frame table lock.
pub(super) fn zc_release_frames(frames: &[PhysAddr]) {
    let mut freed = [PhysAddr::from_usize(0); 64];
    let mut freed_n = 0usize;
    {
        let mut table = FRAME_TABLE.lock();
        for &paddr in frames {
            match table.release_frame(paddr) {
                Ok(true) => {
                    if freed_n < freed.len() {
                        freed[freed_n] = paddr;
                        freed_n += 1;
                    }
                }
                Ok(false) => {}
                Err(err) => {
                    warn!("Failed to release zero-copy frame {paddr:?}: {err:?}");
                }
            }
        }
    }
    for &paddr in &freed[..freed_n] {
        dealloc_frame(paddr, PageSize::Size4K);
    }
}

impl Backend {
    pub fn new_cow(
        start: VirtAddr,
        size: PageSize,
        file: FileBackend,
        file_start: u64,
        file_end: Option<u64>,
    ) -> Self {
        Self::Cow(CowBackend {
            start,
            size,
            file: Some((file, file_start, file_end)),
        })
    }

    pub fn new_alloc(start: VirtAddr, size: PageSize) -> Self {
        Self::Cow(CowBackend {
            start,
            size,
            file: None,
        })
    }
}
