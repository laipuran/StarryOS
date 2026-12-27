// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
//! User address space management.

use alloc::{borrow::ToOwned, string::String, vec, vec::Vec};
use core::{ffi::CStr, iter};

use axerrno::{AxError, AxResult};
use axfs::{CachedFile, FS_CONTEXT, FileBackend};
use axfs_ng_vfs::Location;
use axhal::{
    mem::virt_to_phys,
    paging::{MappingFlags, PageSize},
};
use axsync::Mutex;
use axtask::current;
use kernel_elf_parser::{
    AuxEntry, AuxType, ELFHeaders, ELFHeadersBuilder, ELFParser, app_stack_region_with_execfn,
};
use linux_raw_sys::general::{RLIMIT_STACK, X_OK};
use memory_addr::{MemoryAddr, PAGE_SIZE_4K, VirtAddr};
use ouroboros::self_referencing;
use uluru::LRUCache;

use crate::{
    config::{USER_SPACE_BASE, USER_SPACE_SIZE, USER_STACK_SIZE},
    mm::aspace::{AddrSpace, Backend},
    syscall::check_access_mode,
    task::{AsThread, CredentialIds},
};

/// Linux limits a single argv/envp string to 32 pages, including its NUL.
const MAX_EXEC_ARG_STRLEN: usize = 32 * PAGE_SIZE_4K;
/// Linux keeps at least this many bytes of argv/envp strings available as ARG_MAX.
const MIN_EXEC_ARG_STACK: usize = 32 * PAGE_SIZE_4K;

/// Maximum bytes of argv/envp strings allowed by the process stack rlimit.
pub fn exec_arg_stack_limit(rlimit_stack: u64) -> usize {
    let stack_limit = (USER_STACK_SIZE / 4 * 3).min(USER_STACK_SIZE.saturating_sub(4096));
    let rlimit_limit = usize::try_from(rlimit_stack / 4).unwrap_or(usize::MAX);
    stack_limit.min(rlimit_limit).max(MIN_EXEC_ARG_STACK)
}

/// Validate argv/envp before loading an ELF image or clearing the address space.
pub fn check_exec_arg_limits(
    args: &[String],
    envs: &[String],
    execfn: &str,
    rlimit_stack: u64,
) -> AxResult<()> {
    let limit = exec_arg_stack_limit(rlimit_stack);
    let ptr_count = args
        .len()
        .max(1)
        .checked_add(envs.len())
        .ok_or(AxError::ArgumentListTooLong)?;
    let ptr_bytes = ptr_count
        .checked_mul(core::mem::size_of::<usize>())
        .ok_or(AxError::ArgumentListTooLong)?;
    if ptr_bytes >= limit {
        return Err(AxError::ArgumentListTooLong);
    }

    let mut string_bytes = execfn
        .len()
        .checked_add(1)
        .ok_or(AxError::ArgumentListTooLong)?;
    for string in args.iter().chain(envs.iter()) {
        let len = string
            .len()
            .checked_add(1)
            .ok_or(AxError::ArgumentListTooLong)?;
        if len > MAX_EXEC_ARG_STRLEN {
            return Err(AxError::ArgumentListTooLong);
        }
        string_bytes = string_bytes
            .checked_add(len)
            .ok_or(AxError::ArgumentListTooLong)?;
    }
    if string_bytes > limit - ptr_bytes {
        return Err(AxError::ArgumentListTooLong);
    }
    Ok(())
}

/// Creates a new empty user address space.
pub fn new_user_aspace_empty() -> AxResult<AddrSpace> {
    AddrSpace::new_empty(VirtAddr::from_usize(USER_SPACE_BASE), USER_SPACE_SIZE)
}

/// If the target architecture requires it, the kernel portion of the address
/// space will be copied to the user address space.
pub fn copy_from_kernel(_aspace: &mut AddrSpace) -> AxResult {
    #[cfg(not(any(target_arch = "aarch64", target_arch = "loongarch64")))]
    {
        // ARMv8 (aarch64) and LoongArch64 use separate page tables for user space
        // (aarch64: TTBR0_EL1, LoongArch64: PGDL), so there is no need to copy the
        // kernel portion to the user page table.
        let kspace = axmm::kernel_aspace().lock();
        _aspace.page_table_mut().cursor().copy_from(
            kspace.page_table(),
            kspace.base(),
            kspace.size(),
        );
    }
    Ok(())
}

/// Map the signal trampoline to the user address space.
pub fn map_trampoline(aspace: &mut AddrSpace) -> AxResult {
    let signal_trampoline_paddr =
        virt_to_phys(starry_signal::arch::signal_trampoline_address().into());
    aspace.map_linear(
        crate::config::SIGNAL_TRAMPOLINE.into(),
        signal_trampoline_paddr,
        PAGE_SIZE_4K,
        MappingFlags::READ | MappingFlags::EXECUTE | MappingFlags::USER,
    )?;
    Ok(())
}

fn mapping_flags(flags: xmas_elf::program::Flags) -> MappingFlags {
    let mut mapping_flags = MappingFlags::USER;
    if flags.is_read() {
        mapping_flags |= MappingFlags::READ;
    }
    if flags.is_write() {
        mapping_flags |= MappingFlags::WRITE;
    }
    if flags.is_execute() {
        mapping_flags |= MappingFlags::EXECUTE;
    }
    mapping_flags
}

/// Map the elf file to the user address space.
///
/// # Arguments
/// - `uspace`: The address space of the user app.
/// - `elf`: The elf file.
///
/// # Returns
/// - The entry point of the user app.
fn map_elf<'a>(
    uspace: &mut AddrSpace,
    base: usize,
    entry: &'a ElfCacheEntry,
) -> AxResult<ELFParser<'a>> {
    let elf_parser = ELFParser::new(entry.borrow_elf(), base).map_err(|_| AxError::InvalidData)?;
    let cache = entry.borrow_cache();

    for ph in elf_parser
        .headers()
        .ph
        .iter()
        .filter(|ph| ph.get_type() == Ok(xmas_elf::program::Type::Load))
    {
        let vaddr = ph.virtual_addr as usize + elf_parser.base();
        debug!(
            "Mapping ELF segment: [{:#x?}, {:#x?}) flags: {}",
            vaddr,
            vaddr + ph.mem_size as usize,
            ph.flags
        );
        let seg_pad = vaddr.align_offset_4k();
        assert_eq!(seg_pad, ph.offset as usize % PAGE_SIZE_4K);

        let seg_align_size =
            (ph.mem_size as usize + seg_pad + PAGE_SIZE_4K - 1) & !(PAGE_SIZE_4K - 1);
        let seg_start = VirtAddr::from_usize(vaddr);

        // Note that `offset` might not be aligned to 4K here, and it's
        // backend's responsibility to properly handle it.
        let backend = Backend::new_cow(
            seg_start,
            PageSize::Size4K,
            FileBackend::Cached(cache.clone()),
            ph.offset,
            Some(ph.offset + ph.file_size),
        );
        uspace.map(
            seg_start.align_down_4k(),
            seg_align_size,
            mapping_flags(ph.flags),
            false,
            backend,
        )?;

        // TDOO: flush the I-cache
    }

    Ok(elf_parser)
}

fn map_elf_error(err: &'static str) -> AxError {
    debug!("Failed to parse ELF file: {err}");
    AxError::InvalidExecutable
}

#[self_referencing]
struct ElfCacheEntry {
    cache: CachedFile,
    data: Vec<u8>,
    #[borrows(data)]
    #[covariant]
    elf: ELFHeaders<'this>,
}

impl ElfCacheEntry {
    fn load(loc: Location) -> AxResult<Result<Self, Vec<u8>>> {
        let cache = CachedFile::get_or_create(loc);

        let mut data = vec![0; 4096];
        let read = cache.read_at(&mut data[..], 0)?;
        data.truncate(read);
        match ElfCacheEntry::try_new_or_recover::<AxError>(cache.clone(), data, |data| {
            let builder = ELFHeadersBuilder::new(data).map_err(map_elf_error)?;
            let range = builder.ph_range();
            if range.end as usize <= data.len() {
                builder.build(&data[range.start as usize..range.end as usize])
            } else {
                let mut buf = vec![0; (range.end - range.start) as usize];
                cache.read_at(&mut buf[..], range.start)?;
                builder.build(&buf)
            }
            .map_err(map_elf_error)
        }) {
            Ok(e) => Ok(Ok(e)),
            Err((_, heads)) => Ok(Err(heads.data)),
        }
    }
}

struct ElfLoader(LRUCache<ElfCacheEntry, 32>);

type LoadResult = Result<(VirtAddr, Vec<AuxEntry>), Vec<u8>>;

impl ElfLoader {
    const fn new() -> Self {
        Self(LRUCache::new())
    }

    fn load(&mut self, uspace: &mut AddrSpace, path: &str) -> AxResult<LoadResult> {
        let loc = FS_CONTEXT.lock().resolve(path)?;

        if !self.0.touch(|e| e.borrow_cache().location().ptr_eq(&loc)) {
            match ElfCacheEntry::load(loc)? {
                Ok(e) => {
                    self.0.insert(e);
                }
                Err(data) => {
                    return Ok(Err(data));
                }
            }
        }

        let entry = self.0.front().unwrap();
        let ldso = if let Some(header) = entry
            .borrow_elf()
            .ph
            .iter()
            .find(|ph| ph.get_type() == Ok(xmas_elf::program::Type::Interp))
        {
            let cache = entry.borrow_cache();
            let mut data = vec![0; header.file_size as usize];
            let read = cache.read_at(&mut data[..], header.offset)?;
            assert_eq!(data.len(), read);

            let ldso = CStr::from_bytes_with_nul(&data)
                .ok()
                .and_then(|cstr| cstr.to_str().ok())
                .ok_or(AxError::InvalidInput)?;
            debug!("Loading dynamic linker: {ldso}");
            Some(ldso.to_owned())
        } else {
            None
        };

        let (elf, ldso) = if let Some(ldso) = ldso {
            let loc = FS_CONTEXT.lock().resolve(ldso)?;
            if !self.0.touch(|e| e.borrow_cache().location().ptr_eq(&loc)) {
                let e = ElfCacheEntry::load(loc)?.map_err(|_| AxError::InvalidInput)?;
                self.0.insert(e);
            }

            let mut iter = self.0.iter();
            let ldso = iter.next().unwrap();
            let elf = iter.next().unwrap();
            (elf, Some(ldso))
        } else {
            (entry, None)
        };

        // A missing or unreadable interpreter must leave the caller's image intact.
        uspace.clear();
        map_trampoline(uspace)?;

        let elf = map_elf(uspace, crate::config::USER_SPACE_BASE, elf)?;
        let ldso = ldso
            .map(|elf| map_elf(uspace, crate::config::USER_INTERP_BASE, elf))
            .transpose()?;

        let entry = VirtAddr::from_usize(
            ldso.as_ref()
                .map_or_else(|| elf.entry(), |ldso| ldso.entry()),
        );
        let auxv = elf
            .aux_vector(PAGE_SIZE_4K, ldso.map(|elf| elf.base()))
            .collect::<Vec<_>>();

        Ok(Ok((entry, auxv)))
    }
}

static ELF_LOADER: Mutex<ElfLoader> = Mutex::new(ElfLoader::new());

/// Clear the ELF cache.
///
/// Useful for removing noises during memory leak detect.
#[cfg(feature = "memtrack")]
pub fn clear_elf_cache() {
    ELF_LOADER.lock().0.clear();
}

/// Load the user app to the user address space.
///
/// # Arguments
/// - `uspace`: The address space of the user app.
/// - `args`: The arguments of the user app. The first argument is the path of
///   the user app.
/// - `envs`: The environment variables of the user app.
/// - `check_exec_access`: Whether to enforce execute permission for the
///   executable and any script interpreter.
///
/// # Returns
/// - The entry point of the user app.
/// - The stack pointer of the user app.
pub fn load_user_app(
    uspace: &mut AddrSpace,
    path: Option<&str>,
    args: &[String],
    envs: &[String],
    check_exec_access: bool,
) -> AxResult<(VirtAddr, VirtAddr)> {
    let execfn = path
        .or_else(|| args.first().map(String::as_str))
        .ok_or(AxError::InvalidInput)?;
    load_user_app_with_execfn(uspace, path, args, envs, execfn, check_exec_access)
}

fn check_exec_access(path: &str) -> AxResult<()> {
    let curr = current();
    let proc_data = &curr.as_thread().proc_data;
    let credentials = proc_data.credentials();
    let groups = proc_data.supplementary_groups();
    let loc = FS_CONTEXT.lock().resolve(path)?;
    // vfat exposes a synthetic 0666 mode for every file; keep its files
    // executable as before instead of rejecting them in the permission check.
    if loc.filesystem().name() == "vfat" {
        return Ok(());
    }
    let metadata = loc.metadata()?;
    check_access_mode(
        metadata.mode.bits(),
        metadata.uid,
        metadata.gid,
        credentials.effective_uid,
        credentials.effective_gid,
        &groups,
        X_OK,
    )
}

fn load_user_app_with_execfn(
    uspace: &mut AddrSpace,
    path: Option<&str>,
    args: &[String],
    envs: &[String],
    execfn: &str,
    check_exec: bool,
) -> AxResult<(VirtAddr, VirtAddr)> {
    let rlimit_stack = current()
        .try_as_thread()
        .map_or(USER_STACK_SIZE as u64, |thread| {
            thread.proc_data.rlim.read()[RLIMIT_STACK].current
        });
    check_exec_arg_limits(args, envs, execfn, rlimit_stack)?;

    let path = path
        .or_else(|| args.first().map(String::as_str))
        .ok_or(AxError::InvalidInput)?;

    if check_exec {
        check_exec_access(path)?;
    }

    // FIXME: impl `/proc/self/exe` to let busybox retry running
    if path.ends_with(".sh") {
        let new_args: Vec<String> = iter::once("/bin/sh".to_owned())
            .chain(iter::once(path.to_owned()))
            .chain(args.iter().skip(1).cloned())
            .collect();
        return load_user_app_with_execfn(uspace, None, &new_args, envs, execfn, check_exec);
    }

    let (entry, mut auxv) = match { ELF_LOADER.lock().load(uspace, path)? } {
        Ok((entry, auxv)) => (entry, auxv),
        Err(data) => {
            if data.starts_with(b"#!") {
                let head = &data[2..data.len().min(256)];
                let pos = head.iter().position(|c| *c == b'\n').unwrap_or(head.len());
                let line = core::str::from_utf8(&head[..pos]).map_err(|_| AxError::InvalidInput)?;

                let new_args: Vec<String> = line
                    .trim()
                    .splitn(2, |c: char| c.is_ascii_whitespace())
                    .map(|s| s.trim_ascii().to_owned())
                    .chain(iter::once(path.to_owned()))
                    .chain(args.iter().skip(1).cloned())
                    .collect();
                return load_user_app_with_execfn(
                    uspace, None, &new_args, envs, execfn, check_exec,
                );
            }
            return Err(AxError::InvalidExecutable);
        }
    };

    // Let the dynamic linker decide whether it may honor LD_* variables.
    // Only init is loaded before a process exists; exec keeps the caller's IDs.
    let ids = current()
        .try_as_thread()
        .map_or(CredentialIds::ROOT, |t| t.proc_data.credentials());
    let secure = ids.real_uid != ids.effective_uid || ids.real_gid != ids.effective_gid;
    auxv.extend([
        AuxEntry::new(AuxType::UID, ids.real_uid as usize),
        AuxEntry::new(AuxType::EUID, ids.effective_uid as usize),
        AuxEntry::new(AuxType::GID, ids.real_gid as usize),
        AuxEntry::new(AuxType::EGID, ids.effective_gid as usize),
        AuxEntry::new(AuxType::SECURE, usize::from(secure)),
    ]);

    let ustack_top = VirtAddr::from_usize(crate::config::USER_STACK_TOP);
    let ustack_size = crate::config::USER_STACK_SIZE;
    let ustack_start = ustack_top - ustack_size;
    debug!("Mapping user stack: {ustack_start:#x?} -> {ustack_top:#x?}");

    uspace.map(
        ustack_start,
        ustack_size,
        MappingFlags::READ | MappingFlags::WRITE | MappingFlags::USER,
        false,
        Backend::new_alloc(ustack_start, PageSize::Size4K),
    )?;

    let stack_data = app_stack_region_with_execfn(args, envs, &auxv, execfn, ustack_top.into());
    let user_sp = ustack_top - stack_data.len();
    let user_sp_aligned = user_sp.align_down_4k();
    uspace.populate_area(
        user_sp_aligned,
        (ustack_top - user_sp_aligned).align_up_4k(),
        MappingFlags::READ | MappingFlags::WRITE,
    )?;
    uspace.write(user_sp, stack_data.as_slice())?;

    let heap_start = VirtAddr::from_usize(crate::config::USER_HEAP_BASE);
    let heap_size = crate::config::USER_HEAP_SIZE;
    // Like brk extensions, reserve the range but fault in only touched pages.
    uspace.map(
        heap_start,
        heap_size,
        MappingFlags::READ | MappingFlags::WRITE | MappingFlags::USER,
        false,
        Backend::new_alloc(heap_start, PageSize::Size4K),
    )?;

    Ok((entry, user_sp))
}
