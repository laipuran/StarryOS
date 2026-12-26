// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{collections::btree_map::BTreeMap, sync::Arc, vec::Vec};

use axerrno::{AxError, AxResult};
use axhal::paging::{MappingFlags, PageSize};
use axsync::Mutex;
use axtask::current;
use linux_raw_sys::{ctypes::c_ulong, general::*};
use memory_addr::{PAGE_SIZE_4K, VirtAddr, VirtAddrRange};
use starry_process::Pid;

use super::{
    IPC_CREAT, IPC_EXCL, IPC_PRIVATE, IPC_RMID, IPC_SET, IPC_STAT, IpcPerm, has_ipc_permission,
    next_ipc_id,
};
use crate::{
    config::SHMLBA,
    mm::{Backend, SharedPages, UserPtr, nullable},
    task::AsThread,
    time::realtime,
};

bitflags::bitflags! {
    /// flags for sys_shmat
    #[derive(Debug)]
    struct ShmAtFlags: u32 {
        /* attach read-only else read-write */
        const SHM_RDONLY = 0o10000;
        /* round attach address to SHMLBA */
        const SHM_RND = 0o20000;
        /* take-over region on attach */
        const SHM_REMAP = 0o40000;
    }
}

/// Data structure describing a shared memory segment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShmidDs {
    /// operation permission struct
    shm_perm: IpcPerm,
    /// size of segment in bytes
    shm_segsz: __kernel_size_t,
    /// time of last shmat()
    shm_atime: __kernel_time_t,
    /// time of last shmdt()
    shm_dtime: __kernel_time_t,
    /// time of last change by shmctl()
    pub shm_ctime: __kernel_time_t,
    /// pid of creator
    shm_cpid: __kernel_pid_t,
    /// pid of last shmop
    shm_lpid: __kernel_pid_t,
    /// number of current attaches
    shm_nattch: c_ulong,
    /// ABI padding after shm_nattch in the 64-bit userspace layout.
    _unused0: c_ulong,
    _unused1: c_ulong,
}

impl ShmidDs {
    fn new(
        key: i32,
        size: usize,
        mode: __kernel_mode_t,
        pid: __kernel_pid_t,
        uid: __kernel_uid_t,
        gid: __kernel_gid_t,
    ) -> Self {
        Self {
            shm_perm: IpcPerm {
                key,
                uid,
                gid,
                cuid: uid,
                cgid: gid,
                mode,
                seq: 0,
                pad: 0,
                unused0: 0,
                unused1: 0,
            },
            shm_segsz: size as __kernel_size_t,
            shm_atime: 0,
            shm_dtime: 0,
            shm_ctime: realtime().as_secs() as __kernel_time_t,
            shm_cpid: pid,
            shm_lpid: pid,
            shm_nattch: 0,
            _unused0: 0,
            _unused1: 0,
        }
    }
}

/// This struct is used to maintain the shmem in kernel.
pub struct ShmInner {
    /// Shared memory segment identifier.
    pub shmid: i32,
    /// Number of pages in the shared memory segment.
    pub page_num: usize,
    /// Virtual ranges for each attachment, grouped by process.
    va_range: BTreeMap<Pid, BTreeMap<VirtAddr, VirtAddrRange>>,
    /// physical pages
    pub phys_pages: Option<Arc<SharedPages>>,
    /// whether remove on last detach, see shm_ctl
    pub rmid: bool,
    /// Mapping flags used for this shared memory segment.
    pub mapping_flags: MappingFlags,
    /// c type struct, used in shm_ctl
    pub shmid_ds: ShmidDs,
}

impl ShmInner {
    /// Creates a new [`ShmInner`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: i32,
        shmid: i32,
        size: usize,
        mode: __kernel_mode_t,
        mapping_flags: MappingFlags,
        pid: Pid,
        uid: __kernel_uid_t,
        gid: __kernel_gid_t,
    ) -> Self {
        ShmInner {
            shmid,
            page_num: memory_addr::align_up_4k(size) / PAGE_SIZE_4K,
            va_range: BTreeMap::new(),
            phys_pages: None,
            rmid: false,
            mapping_flags,
            shmid_ds: ShmidDs::new(key, size, mode, pid as __kernel_pid_t, uid, gid),
        }
    }

    /// Checks an existing segment for `shmget()` and updates the last-operator pid.
    pub fn try_update(
        &mut self,
        size: usize,
        shmflg: usize,
        uid: u32,
        gid: u32,
        pid: Pid,
    ) -> AxResult<isize> {
        let excl = (IPC_CREAT | IPC_EXCL) as usize;
        if shmflg & excl == excl {
            return Err(AxError::AlreadyExists);
        }
        if size as __kernel_size_t > self.shmid_ds.shm_segsz {
            return Err(AxError::InvalidInput);
        }
        let requested_mode = (shmflg >> 6) | (shmflg >> 3) | shmflg;
        if (requested_mode & 0o4 != 0
            && !has_ipc_permission(&self.shmid_ds.shm_perm, uid, gid, false))
            || (requested_mode & 0o2 != 0
                && !has_ipc_permission(&self.shmid_ds.shm_perm, uid, gid, true))
        {
            return Err(AxError::PermissionDenied);
        }
        self.shmid_ds.shm_lpid = pid as i32;
        Ok(self.shmid as isize)
    }

    /// Maps the given physical shared pages to this shared memory segment.
    pub fn map_to_phys(&mut self, phys_pages: Arc<SharedPages>) {
        self.phys_pages = Some(phys_pages);
    }

    /// Returns the number of active attachments to this shared memory segment.
    pub fn attach_count(&self) -> usize {
        self.va_range.values().map(BTreeMap::len).sum()
    }

    /// Returns the virtual address range associated with an attachment.
    pub fn get_addr_range(&self, pid: Pid, addr: VirtAddr) -> Option<VirtAddrRange> {
        self.va_range.get(&pid)?.get(&addr).cloned()
    }

    /// Called by sys_shmat
    pub fn attach_process(&mut self, pid: Pid, va_range: VirtAddrRange) {
        self.va_range
            .entry(pid)
            .or_default()
            .insert(va_range.start, va_range);
        self.shmid_ds.shm_nattch += 1;
        self.shmid_ds.shm_lpid = pid as __kernel_pid_t;
        self.shmid_ds.shm_atime = realtime().as_secs() as __kernel_time_t;
    }

    /// Called by sys_shmdt
    pub fn detach_process(&mut self, pid: Pid, addr: VirtAddr) {
        let ranges = self.va_range.get_mut(&pid).expect("attached shm process");
        assert!(ranges.remove(&addr).is_some());
        if ranges.is_empty() {
            self.va_range.remove(&pid);
        }
        self.shmid_ds.shm_nattch -= 1;
        self.shmid_ds.shm_lpid = pid as __kernel_pid_t;
        self.shmid_ds.shm_dtime = realtime().as_secs() as __kernel_time_t;
    }
}

/// A bidirectional BTreeMap, allowing lookup by key or value.
/// TODO: I don't know where to put this, so I put it here.
#[derive(Debug, Clone)]
pub struct BiBTreeMap<K, V>
where
    K: Ord + Clone,
    V: Ord + Clone,
{
    forward: BTreeMap<K, V>,
    reverse: BTreeMap<V, K>,
}

impl<K, V> BiBTreeMap<K, V>
where
    K: Ord + Clone,
    V: Ord + Clone,
{
    /// Creates a new empty [`BiBTreeMap`].
    pub const fn new() -> Self {
        BiBTreeMap {
            forward: BTreeMap::new(),
            reverse: BTreeMap::new(),
        }
    }

    /// Inserts a key-value pair into the map, replacing any existing mapping
    /// for either key or value.
    pub fn insert(&mut self, key: K, value: V) {
        if let Some(old_key) = self.reverse.insert(value.clone(), key.clone()) {
            self.forward.remove(&old_key);
        }
        if let Some(old_value) = self.forward.insert(key, value.clone()) {
            self.reverse.remove(&old_value);
        }
    }

    /// Returns a reference to the value corresponding to the given key, if it
    /// exists.
    pub fn get_by_key(&self, key: &K) -> Option<&V> {
        self.forward.get(key)
    }

    /// Removes a key-value pair by value, returning the key if it existed.
    pub fn remove_by_value(&mut self, value: &V) -> Option<K> {
        if let Some(key) = self.reverse.remove(value) {
            self.forward.remove(&key);
            Some(key)
        } else {
            None
        }
    }
}

impl<K, V> Default for BiBTreeMap<K, V>
where
    K: Ord + Clone,
    V: Ord + Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

/// This struct is used to manage the relationship between the shmem and
/// processes. note: this struct do not modify the struct ShmInner, but only
/// manage the mapping.
pub struct ShmManager {
    /// key <-> shm_id
    key_shmid: BiBTreeMap<i32, i32>,
    /// shm_id -> shm_inner
    shmid_inner: BTreeMap<i32, Arc<Mutex<ShmInner>>>,
    /// pid -> vaddr -> shm_id. A segment can be attached repeatedly by one process.
    pid_shmid_vaddr: BTreeMap<Pid, BTreeMap<VirtAddr, i32>>,
}

impl ShmManager {
    const fn new() -> Self {
        ShmManager {
            key_shmid: BiBTreeMap::new(),
            shmid_inner: BTreeMap::new(),
            pid_shmid_vaddr: BTreeMap::new(),
        }
    }

    /// Returns the shared memory ID associated with the given key.
    pub fn get_shmid_by_key(&self, key: i32) -> Option<i32> {
        self.key_shmid.get_by_key(&key).cloned()
    }

    /// Returns the shared memory inner structure [`ShmInner`] associated with
    /// the given shared memory ID.
    pub fn get_inner_by_shmid(&self, shmid: i32) -> Option<Arc<Mutex<ShmInner>>> {
        self.shmid_inner.get(&shmid).cloned()
    }

    /// Returns the shared memory ID associated with the given pid and virtual
    /// address.
    pub fn get_shmid_by_vaddr(&self, pid: Pid, vaddr: VirtAddr) -> Option<i32> {
        self.pid_shmid_vaddr
            .get(&pid)
            .and_then(|map| map.get(&vaddr))
            .cloned()
    }

    // used by garbage collection
    #[allow(dead_code)]
    fn find_vaddr_by_shmid(&self, pid: Pid, shmid: i32) -> Option<VirtAddr> {
        self.pid_shmid_vaddr.get(&pid).and_then(|map| {
            map.iter()
                .find_map(|(addr, id)| (*id == shmid).then_some(*addr))
        })
    }

    /// Inserts a mapping from a key to a shared memory ID.
    pub fn insert_key_shmid(&mut self, key: i32, shmid: i32) {
        self.key_shmid.insert(key, shmid);
    }

    /// Inserts a mapping from a shared memory ID to its inner
    /// structure [`ShmInner`].
    pub fn insert_shmid_inner(&mut self, shmid: i32, shm_inner: Arc<Mutex<ShmInner>>) {
        self.shmid_inner.insert(shmid, shm_inner);
    }

    /// Indexes an attachment by process and virtual address.
    pub fn insert_shmid_vaddr(&mut self, pid: Pid, shmid: i32, vaddr: VirtAddr) {
        self.pid_shmid_vaddr
            .entry(pid)
            .or_default()
            .insert(vaddr, shmid);
    }

    /// Removes the mapping from a process and shared memory address.
    pub fn remove_shmaddr(&mut self, pid: Pid, shmaddr: VirtAddr) {
        let mut empty: bool = false;
        if let Some(map) = self.pid_shmid_vaddr.get_mut(&pid) {
            map.remove(&shmaddr);
            empty = map.is_empty();
        }
        if empty {
            self.pid_shmid_vaddr.remove(&pid);
        }
    }

    // called when a process exit
    fn remove_pid(&mut self, pid: Pid) {
        self.pid_shmid_vaddr.remove(&pid);
    }

    /// Removes the shared memory segment.
    pub fn remove_shmid(&mut self, shmid: i32) {
        self.key_shmid.remove_by_value(&shmid);
        self.shmid_inner.remove(&shmid);
        // for map in self.pid_shmid_vaddr.values() {
        // assert!(map.get_by_key(&shmid).is_none());
        // }
    }

    /// Clear all shared memory segments related to the process.
    pub fn clear_proc_shm(&mut self, pid: Pid) {
        let attachments = self
            .pid_shmid_vaddr
            .get(&pid)
            .map(|map| {
                map.iter()
                    .map(|(addr, shmid)| (*addr, *shmid))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        for (addr, shmid) in attachments {
            if let Some(shm_inner) = self.get_inner_by_shmid(shmid) {
                let mut shm_inner = shm_inner.lock();
                shm_inner.detach_process(pid, addr);
                if shm_inner.rmid && shm_inner.attach_count() == 0 {
                    self.remove_shmid(shmid);
                }
            }
        }
        self.remove_pid(pid);
    }
}

/// Global shared memory manager.
pub static SHM_MANAGER: Mutex<ShmManager> = Mutex::new(ShmManager::new());

pub fn sys_shmget(key: i32, size: usize, shmflg: usize) -> AxResult<isize> {
    let page_num = memory_addr::align_up_4k(size) / PAGE_SIZE_4K;
    if page_num == 0 {
        return Err(AxError::InvalidInput);
    }

    // Mode bits submitted to shmget only control IPC permissions; a successful
    // shmat maps the segment readable and writable unless SHM_RDONLY is used.
    let mut mapping_flags = MappingFlags::from_name("USER").unwrap();
    mapping_flags.insert(MappingFlags::READ | MappingFlags::WRITE);
    if shmflg & 0o100 != 0 {
        mapping_flags.insert(MappingFlags::EXECUTE);
    }

    let curr = current();
    let cur_pid = curr.as_thread().proc_data.proc.pid();
    let credentials = curr.as_thread().proc_data.credentials();
    let mode = (shmflg & 0o777) as __kernel_mode_t;
    let mut shm_manager = SHM_MANAGER.lock();

    if key != IPC_PRIVATE {
        // This process has already created a shared memory segment with the same key
        if let Some(shmid) = shm_manager.get_shmid_by_key(key) {
            let shm_inner = shm_manager
                .get_inner_by_shmid(shmid)
                .ok_or(AxError::InvalidInput)?;
            let mut shm_inner = shm_inner.lock();
            return shm_inner.try_update(
                size,
                shmflg,
                credentials.effective_uid,
                credentials.effective_gid,
                cur_pid,
            );
        }
    }

    // Create a new shm_inner
    let shmid = next_ipc_id();
    let shm_inner = Arc::new(Mutex::new(ShmInner::new(
        key,
        shmid,
        size,
        mode,
        mapping_flags,
        cur_pid,
        credentials.effective_uid as __kernel_uid_t,
        credentials.effective_gid as __kernel_gid_t,
    )));
    shm_manager.insert_key_shmid(key, shmid);
    shm_manager.insert_shmid_inner(shmid, shm_inner);

    Ok(shmid as isize)
}

pub fn sys_shmat(shmid: i32, addr: usize, shmflg: u32) -> AxResult<isize> {
    let shm_flg = ShmAtFlags::from_bits_truncate(shmflg);
    let mut requested_addr = addr;
    if requested_addr != 0 {
        if requested_addr & (SHMLBA - 1) != 0 {
            if shm_flg.contains(ShmAtFlags::SHM_RND) {
                requested_addr &= !(SHMLBA - 1);
                if requested_addr == 0 && shm_flg.contains(ShmAtFlags::SHM_REMAP) {
                    return Err(AxError::InvalidInput);
                }
            } else {
                return Err(AxError::InvalidInput);
            }
        }
    } else if shm_flg.contains(ShmAtFlags::SHM_REMAP) {
        return Err(AxError::InvalidInput);
    }

    let shm_inner = {
        let shm_manager = SHM_MANAGER.lock();
        shm_manager
            .get_inner_by_shmid(shmid)
            .ok_or(AxError::InvalidInput)?
    };
    let curr = current();
    let proc_data = &curr.as_thread().proc_data;
    let credentials = proc_data.credentials();
    let (mut mapping_flags, length, phys_pages) = {
        let mut shm_inner = shm_inner.lock();
        let can_read = has_ipc_permission(
            &shm_inner.shmid_ds.shm_perm,
            credentials.effective_uid,
            credentials.effective_gid,
            false,
        );
        let can_write = shm_flg.contains(ShmAtFlags::SHM_RDONLY)
            || has_ipc_permission(
                &shm_inner.shmid_ds.shm_perm,
                credentials.effective_uid,
                credentials.effective_gid,
                true,
            );
        if !can_read || !can_write {
            return Err(AxError::PermissionDenied);
        }
        let mapping_flags = shm_inner.mapping_flags;
        let length = shm_inner.page_num * PAGE_SIZE_4K;
        let phys_pages = match shm_inner.phys_pages.clone() {
            Some(pages) => pages,
            None => {
                let pages = Arc::new(SharedPages::new(length, PageSize::Size4K)?);
                shm_inner.map_to_phys(pages.clone());
                pages
            }
        };
        (mapping_flags, length, phys_pages)
    };

    if shm_flg.contains(ShmAtFlags::SHM_RDONLY) {
        mapping_flags.remove(MappingFlags::WRITE);
    }

    let pid = proc_data.proc.pid();
    let mut aspace = proc_data.aspace.lock();

    let start_addr = if requested_addr != 0 {
        let start = VirtAddr::from(requested_addr);
        let end = requested_addr
            .checked_add(length)
            .map(VirtAddr::from)
            .ok_or(AxError::InvalidInput)?;
        if !aspace.contains_range(start, length) {
            return Err(AxError::NoMemory);
        }
        if shm_flg.contains(ShmAtFlags::SHM_REMAP) {
            // SHM_REMAP takes over the existing mapping at the fixed address.
            aspace.unmap(start, length)?;
        } else {
            let limit = VirtAddrRange::new(start, end);
            if aspace.find_free_area(start, length, limit, PAGE_SIZE_4K) != Some(start) {
                return Err(AxError::InvalidInput);
            }
        }
        start
    } else {
        // Allocate a distinct virtual address range for each attachment.
        let limit = VirtAddrRange::new(aspace.base(), aspace.end());
        let mut hint = (aspace.base().as_usize() + SHMLBA - 1) & !(SHMLBA - 1);
        loop {
            let start = aspace
                .find_free_area(VirtAddr::from(hint), length, limit, PAGE_SIZE_4K)
                .ok_or(AxError::NoMemory)?;
            let start_addr = start.as_usize();
            if start_addr & (SHMLBA - 1) == 0 {
                break start;
            }
            hint = start_addr
                .checked_add(SHMLBA - 1)
                .map(|addr| addr & !(SHMLBA - 1))
                .ok_or(AxError::NoMemory)?;
        }
    };
    let end_addr = VirtAddr::from(start_addr.as_usize() + length);
    let va_range = VirtAddrRange::new(start_addr, end_addr);

    info!(
        "Process {} alloc shm virt addr start: {:#x}, size: {}, mapping_flags: {:#x?}",
        pid,
        start_addr.as_usize(),
        length,
        mapping_flags
    );

    // Map this attachment to the segment's shared page set.
    let backend = Backend::new_shared(start_addr, phys_pages);
    // Reserve the attachment before mapping so IPC_RMID cannot remove the
    // segment between mapping and attachment bookkeeping.
    {
        let mut shm_manager = SHM_MANAGER.lock();
        let shm_inner_ref = shm_manager
            .get_inner_by_shmid(shmid)
            .ok_or(AxError::InvalidInput)?;
        let mut shm_inner = shm_inner_ref.lock();
        shm_manager.insert_shmid_vaddr(pid, shmid, start_addr);
        shm_inner.attach_process(pid, va_range);
    }

    if let Err(error) = aspace.map(start_addr, length, mapping_flags, false, backend) {
        let mut shm_manager = SHM_MANAGER.lock();
        shm_manager.remove_shmaddr(pid, start_addr);
        if let Some(shm_inner_ref) = shm_manager.get_inner_by_shmid(shmid) {
            let mut shm_inner = shm_inner_ref.lock();
            shm_inner.detach_process(pid, start_addr);
            if shm_inner.rmid && shm_inner.attach_count() == 0 {
                shm_manager.remove_shmid(shmid);
            }
        }
        return Err(error);
    }
    Ok(start_addr.as_usize() as isize)
}

pub fn sys_shmctl(shmid: i32, cmd: u32, buf: UserPtr<ShmidDs>) -> AxResult<isize> {
    let shm_inner = {
        let shm_manager = SHM_MANAGER.lock();
        shm_manager
            .get_inner_by_shmid(shmid)
            .ok_or(AxError::InvalidInput)?
    };
    let mut shm_inner = shm_inner.lock();

    let cmd = cmd as i32;
    if cmd == IPC_SET {
        shm_inner.shmid_ds = *buf.get_as_mut()?;
        shm_inner.shmid_ds.shm_ctime = realtime().as_secs() as __kernel_time_t;
    } else if cmd == IPC_STAT {
        if let Some(shmid_ds) = nullable!(buf.get_as_mut())? {
            *shmid_ds = shm_inner.shmid_ds;
        }
    } else if cmd == IPC_RMID {
        shm_inner.rmid = true;
        if shm_inner.attach_count() == 0 {
            drop(shm_inner);
            SHM_MANAGER.lock().remove_shmid(shmid);
        }
    } else {
        return Err(AxError::InvalidInput);
    }

    Ok(0)
}

// Garbage collection for shared memory:
// 1. when the process call sys_shmdt, delete everything related to shmaddr,
//    including map 'shmid_vaddr';
// 2. when the last process detach the shared memory and this shared memory was
//    specified with IPC_RMID, delete everything related to this shared memory,
//    including all the 3 maps;
// 3. when a process exit, delete everything related to this process, including
//    2 maps: 'shmid_vaddr' and 'shmid_inner';
//
// The attach between the process and the shared memory occurs in sys_shmat,
//  and the detach occurs in sys_shmdt, or when the process exits.

// Note: all the below delete functions only delete the mapping between the
// shm_id and the shm_inner,   but the shm_inner is not deleted or modifyed!
pub fn sys_shmdt(shmaddr: usize) -> AxResult<isize> {
    let shmaddr = VirtAddr::from(shmaddr);

    let curr = current();
    let proc_data = &curr.as_thread().proc_data;

    let pid = proc_data.proc.pid();
    let (shmid, va_range) = {
        let shm_manager = SHM_MANAGER.lock();
        let shmid = shm_manager
            .get_shmid_by_vaddr(pid, shmaddr)
            .ok_or(AxError::InvalidInput)?;
        let shm_inner = shm_manager
            .get_inner_by_shmid(shmid)
            .ok_or(AxError::InvalidInput)?;
        let va_range = shm_inner
            .lock()
            .get_addr_range(pid, shmaddr)
            .ok_or(AxError::InvalidInput)?;
        (shmid, va_range)
    };

    let mut aspace = proc_data.aspace.lock();
    aspace.unmap(va_range.start, va_range.size())?;
    drop(aspace);

    let mut shm_manager = SHM_MANAGER.lock();
    shm_manager.remove_shmaddr(pid, shmaddr);
    let shm_inner_ref = shm_manager
        .get_inner_by_shmid(shmid)
        .ok_or(AxError::InvalidInput)?;
    let mut shm_inner = shm_inner_ref.lock();
    shm_inner.detach_process(pid, shmaddr);

    if shm_inner.rmid && shm_inner.attach_count() == 0 {
        shm_manager.remove_shmid(shmid);
    }

    Ok(0)
}
