//! Page-pinned zero-copy loopback receive/send support.
//!
//! Only resident, writable private-Cow user pages are pinned or replaced.
//! Pinned frames keep a reference in the Cow backend's frame table, and their
//! PTEs are downgraded to read-only so later user writes break COW and keep
//! the queued snapshot intact.

use axhal::paging::MappingFlags;
use axnet::ZcSeg;
use axtask::current;
use memory_addr::{MemoryAddr, PAGE_SIZE_4K, PhysAddr, VirtAddr};

use crate::{
    mm::{Backend, zc_pin_frames, zc_release_frames},
    task::AsThread,
};

const MAX_ZC_PAGES: usize = 64;

fn release_page(pa: usize) {
    zc_release_frames(&[PhysAddr::from_usize(pa)]);
}

pub(crate) fn init() {
    axnet::set_zc_release_hook(release_page);
}

fn cow_writable_range(aspace: &crate::mm::AddrSpace, start: VirtAddr, len: usize) -> bool {
    if len == 0 || !start.is_aligned_4k() || len % PAGE_SIZE_4K != 0 {
        return false;
    }
    if !aspace.contains_range(start, len) {
        return false;
    }
    let end = start + len;
    let Some(area) = aspace.find_area(start) else {
        return false;
    };
    if area.start() > start || area.end() < end {
        return false;
    }
    matches!(area.backend(), Backend::Cow(_))
        && area
            .flags()
            .contains(MappingFlags::READ | MappingFlags::WRITE)
}

/// Pin `[ptr, ptr + len)` for a loopback zero-copy send. On success fills
/// `out` with full-page segments carrying one frame reference each.
pub(crate) fn pin_user_pages(ptr: usize, len: usize, out: &mut [ZcSeg]) -> Option<usize> {
    if ptr % PAGE_SIZE_4K != 0 || len == 0 || len % PAGE_SIZE_4K != 0 {
        return None;
    }
    let pages = len / PAGE_SIZE_4K;
    if pages > out.len() || pages > MAX_ZC_PAGES {
        return None;
    }
    let start = VirtAddr::from_usize(ptr);
    let current = current();
    let mut aspace = current.as_thread().proc_data.aspace.lock();
    if !cow_writable_range(&aspace, start, len) {
        return None;
    }

    let mut clear_write = false;
    let mut pas = [PhysAddr::from_usize(0); MAX_ZC_PAGES];
    let mut bad = false;
    if aspace
        .page_table()
        .query_range_4k(start, pages, |i, pa, pflags| {
            if !pflags.contains(MappingFlags::USER | MappingFlags::READ)
                || pa.as_usize() % PAGE_SIZE_4K != 0
            {
                bad = true;
            }
            if pflags.contains(MappingFlags::WRITE) {
                clear_write = true;
            }
            pas[i] = pa;
        })
        .is_err()
        || bad
    {
        return None;
    }

    if clear_write {
        let mut cursor = aspace.page_table_mut().cursor();
        if cursor.clear_write_range_4k(start, pages).is_err() {
            return None;
        }
        drop(cursor);
    }

    if !zc_pin_frames(&pas[..pages]) {
        return None;
    }
    for i in 0..pages {
        out[i] = ZcSeg {
            pa: pas[i].as_usize(),
            off: 0,
            len: PAGE_SIZE_4K as u32,
        };
    }
    Some(pages)
}

/// Release one reference for each pinned segment.
pub(crate) fn release_pages(segs: &[ZcSeg]) {
    let mut pas = [PhysAddr::from_usize(0); MAX_ZC_PAGES];
    let mut n = 0usize;
    for seg in segs {
        if n == pas.len() {
            zc_release_frames(&pas[..n]);
            n = 0;
        }
        pas[n] = PhysAddr::from_usize(seg.pa);
        n += 1;
    }
    if n > 0 {
        zc_release_frames(&pas[..n]);
    }
}

/// Validate a destination range, pop ready zc pages via `pop`, and install
/// those frames into the destination PTEs. Returns bytes consumed or `None`
/// when the caller should fall back to the ordinary copy path.
pub(crate) fn recv_zc_pages<F>(ptr: usize, len: usize, pop: F) -> Option<usize>
where
    F: FnOnce(&mut [ZcSeg]) -> Option<usize>,
{
    if ptr % PAGE_SIZE_4K != 0 || len == 0 || len % PAGE_SIZE_4K != 0 {
        return None;
    }
    let max_pages = (len / PAGE_SIZE_4K).min(MAX_ZC_PAGES);
    if max_pages == 0 {
        return None;
    }
    let start = VirtAddr::from_usize(ptr);
    let current = current();
    let mut aspace = current.as_thread().proc_data.aspace.lock();
    if !cow_writable_range(&aspace, start, len) {
        return None;
    }

    // Validate and snapshot all destination PTEs in one table-walk pass.
    let mut old_pas = [PhysAddr::from_usize(0); MAX_ZC_PAGES];
    let mut old_flags = [MappingFlags::empty(); MAX_ZC_PAGES];
    let mut bad = false;
    if aspace
        .page_table()
        .query_range_4k(start, max_pages, |i, pa, pflags| {
            if !pflags.contains(MappingFlags::USER | MappingFlags::READ)
                || pa.as_usize() % PAGE_SIZE_4K != 0
            {
                bad = true;
            }
            old_pas[i] = pa;
            old_flags[i] = pflags;
        })
        .is_err()
        || bad
    {
        return None;
    }

    let mut out = [ZcSeg::default(); MAX_ZC_PAGES];
    let bytes = pop(&mut out[..max_pages])?;
    if bytes == 0 || bytes % PAGE_SIZE_4K != 0 {
        if bytes > 0 {
            release_pages(&out[..(bytes / PAGE_SIZE_4K).min(max_pages)]);
        }
        return None;
    }
    let pages = bytes / PAGE_SIZE_4K;
    if pages > max_pages {
        release_pages(&out[..max_pages.min(MAX_ZC_PAGES)]);
        return None;
    }
    for seg in &out[..pages] {
        if seg.off != 0 || seg.len as usize != PAGE_SIZE_4K || seg.pa % PAGE_SIZE_4K != 0 {
            release_pages(&out[..pages]);
            return None;
        }
    }

    // Remap only PTEs whose physical frame actually changed. In steady state
    // iperf reuses the same aligned buffers, so the PTE already points at the
    // sender page and only the fresh queue reference must be dropped.
    let mut remap_pages = 0usize;
    for i in 0..pages {
        if old_pas[i] != PhysAddr::from_usize(out[i].pa)
            || old_flags[i].contains(MappingFlags::WRITE)
        {
            remap_pages += 1;
        }
    }
    if remap_pages > 0 {
        let mut cursor = aspace.page_table_mut().cursor();
        let old_pas_ref = &old_pas[..pages];
        let out_ref = &out[..pages];
        if cursor
            .remap_range_4k(start, pages, |i, _old_pa, old_flags| {
                let new_pa = PhysAddr::from_usize(out_ref[i].pa);
                if old_pas_ref[i] != new_pa || old_flags.contains(MappingFlags::WRITE) {
                    Some((new_pa, old_flags - MappingFlags::WRITE))
                } else {
                    None
                }
            })
            .is_err()
        {
            release_pages(&out[..pages]);
            return None;
        }
        drop(cursor);
    }

    // Each consumed queue reference is replaced by the PTE reference (or
    // dropped when the PTE was left untouched), so release one old/pinned
    // reference per page in one batch.
    zc_release_frames(&old_pas[..pages]);
    Some(bytes)
}
