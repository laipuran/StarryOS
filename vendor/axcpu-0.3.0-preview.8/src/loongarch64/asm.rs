//! Wrapper functions for assembly instructions.

use core::{
    arch::asm,
    sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering},
};

use loongArch64::register::{crmd, ecfg, eentry, pgdh, pgdl};
use memory_addr::{PhysAddr, VirtAddr};

/// Allows the current CPU to respond to interrupts.
#[inline]
pub fn enable_irqs() {
    crmd::set_ie(true)
}

/// Makes the current CPU to ignore interrupts.
#[inline]
pub fn disable_irqs() {
    crmd::set_ie(false)
}

/// Returns whether the current CPU is allowed to respond to interrupts.
#[inline]
pub fn irqs_enabled() -> bool {
    crmd::read().ie()
}

/// Relaxes the current CPU and waits for interrupts.
///
/// It must be called with interrupts enabled, otherwise it will never return.
#[inline]
pub fn wait_for_irqs() {
    unsafe { loongArch64::asm::idle() }
}

/// Halt the current CPU.
#[inline]
pub fn halt() {
    disable_irqs();
    unsafe { loongArch64::asm::idle() }
}

/// Reads the current page table root register for user space (`PGDL`).
///
/// Returns the physical address of the page table root.
#[inline]
pub fn read_user_page_table() -> PhysAddr {
    PhysAddr::from(pgdl::read().base())
}

/// Reads the current page table root register for kernel space (`PGDH`).
///
/// Returns the physical address of the page table root.
#[inline]
pub fn read_kernel_page_table() -> PhysAddr {
    PhysAddr::from(pgdh::read().base())
}

/// Writes the register to update the current page table root for user space
/// (`PGDL`).
///
/// Note that the TLB is **NOT** flushed after this operation.
///
/// # Safety
///
/// This function is unsafe as it changes the virtual memory address space.
pub unsafe fn write_user_page_table(root_paddr: PhysAddr) {
    pgdl::set_base(root_paddr.as_usize() as _);
}

/// Writes the address space identifier (`ASID`).
///
/// # Safety
///
/// This function is unsafe as it changes how the TLB matches user mappings.
#[inline]
pub unsafe fn write_asid(asid: u32) {
    let mut value = asid as usize;
    unsafe {
        core::arch::asm!("csrwr {},{}", inout(reg) value, const 0x18);
    }
}

/// Writes the register to update the current page table root for kernel space
/// (`PGDH`).
///
/// Note that the TLB is **NOT** flushed after this operation.
///
/// # Safety
///
/// This function is unsafe as it changes the virtual memory address space.
pub unsafe fn write_kernel_page_table(root_paddr: PhysAddr) {
    pgdh::set_base(root_paddr.as_usize());
}

/// Flushes the TLB.
///
/// If `vaddr` is [`None`], flushes the entire TLB. Otherwise, flushes the TLB
/// entry that maps the given virtual address.
#[inline]
pub fn flush_tlb(vaddr: Option<VirtAddr>) {
    unsafe {
        if let Some(vaddr) = vaddr {
            // <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#_dbar>
            //
            // Only after all previous load/store access operations are completely
            // executed, the DBAR 0 instruction can be executed; and only after the
            // execution of DBAR 0 is completed, all subsequent load/store access
            // operations can be executed.
            //
            // <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#_invtlb>
            //
            // formats: invtlb op, asid, addr
            //
            // op 0x6: Clear all page table entries with G=1 or ASID equal to the
            // register specified ASID, and VA equal to the register specified VA.
            // This also invalidates global kernel mappings when their PTEs change.
            //
            // When the operation indicated by op does not require an ASID, the
            // general register rj should be set to r0.
            let asid: usize;
            asm!("csrrd {}, 0x18", out(reg) asid);
            asm!(
                "dbar 0; invtlb 0x06, {asid}, {reg}",
                asid = in(reg) asid,
                reg = in(reg) vaddr.as_usize()
            );
        } else {
            // op 0x0: Clear all page table entries
            asm!("dbar 0; invtlb 0x00, $r0, $r0");
        }
    }
}

/// Flushes TLB entries with G=0 (user mappings), preserving global (G=1) entries.
#[inline]
pub fn flush_user_tlb() {
    unsafe {
        // op 0x3: Clear all page table entries with G=0 (non-global).
        asm!("dbar 0; invtlb 0x03, $r0, $r0");
    }
}

const ASID_SLOTS: usize = 256;
const MAX_ASID: u32 = 1023;

static ASID_LOCK: AtomicBool = AtomicBool::new(false);
static ASID_ROOTS: [AtomicUsize; ASID_SLOTS] = [const { AtomicUsize::new(0) }; ASID_SLOTS];
static ASID_VALS: [AtomicU32; ASID_SLOTS] = [const { AtomicU32::new(0) }; ASID_SLOTS];
static ASID_USED: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];
static ASID_DIRTY: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];
static NEXT_ASID: AtomicU32 = AtomicU32::new(1);

fn with_asid_lock<R>(f: impl FnOnce() -> R) -> R {
    let was_enabled = irqs_enabled();
    disable_irqs();
    while ASID_LOCK
        .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        core::hint::spin_loop();
    }
    let result = f();
    ASID_LOCK.store(false, Ordering::Release);
    if was_enabled {
        enable_irqs();
    }
    result
}

fn invalidate_asid(asid: u32) {
    unsafe {
        asm!(
            "dbar 0; invtlb 0x04, {asid}, $r0",
            asid = in(reg) asid as usize
        );
    }
}

fn alloc_asid_locked() -> u32 {
    let start = NEXT_ASID.load(Ordering::Relaxed).clamp(1, MAX_ASID);
    for step in 0..MAX_ASID {
        let asid = ((start - 1 + step) % MAX_ASID) + 1;
        let word = asid as usize / 64;
        let bit = 1u64 << (asid as usize % 64);
        if ASID_USED[word].load(Ordering::Relaxed) & bit == 0 {
            ASID_USED[word].fetch_or(bit, Ordering::Relaxed);
            if ASID_DIRTY[word].load(Ordering::Relaxed) & bit != 0 {
                invalidate_asid(asid);
                ASID_DIRTY[word].fetch_and(!bit, Ordering::Relaxed);
            }
            NEXT_ASID.store(if asid == MAX_ASID { 1 } else { asid + 1 }, Ordering::Relaxed);
            return asid;
        }
    }
    0
}

fn free_asid_locked(asid: u32) {
    if asid == 0 || asid > MAX_ASID {
        return;
    }
    let asid = asid as usize;
    let word = asid / 64;
    let bit = 1u64 << (asid % 64);
    ASID_USED[word].fetch_and(!bit, Ordering::Relaxed);
    ASID_DIRTY[word].fetch_or(bit, Ordering::Relaxed);
}

/// Registers a user page-table root and assigns it a fresh TLB ASID.
///
/// Returns 0 when the ASID table is full; such address spaces fall back to
/// flushing the user TLB on every switch.
pub fn register_aspace_asid(root: PhysAddr) -> u32 {
    with_asid_lock(|| {
        let root = root.as_usize();
        if root == 0 {
            return 0;
        }
        let mut free_slot = None;
        for i in 0..ASID_SLOTS {
            let existing = ASID_ROOTS[i].load(Ordering::Relaxed);
            if existing == root {
                let old = ASID_VALS[i].load(Ordering::Relaxed);
                free_asid_locked(old);
                let asid = alloc_asid_locked();
                if asid == 0 {
                    ASID_ROOTS[i].store(0, Ordering::Relaxed);
                    ASID_VALS[i].store(0, Ordering::Relaxed);
                } else {
                    ASID_VALS[i].store(asid, Ordering::Relaxed);
                }
                return asid;
            }
            if existing == 0 && free_slot.is_none() {
                free_slot = Some(i);
            }
        }
        let Some(slot) = free_slot else {
            return 0;
        };
        let asid = alloc_asid_locked();
        if asid == 0 {
            return 0;
        }
        ASID_ROOTS[slot].store(root, Ordering::Relaxed);
        ASID_VALS[slot].store(asid, Ordering::Relaxed);
        asid
    })
}

/// Looks up the ASID assigned to a registered user page-table root.
///
/// Returns 0 when the root uses the flush-on-switch fallback.
pub fn lookup_aspace_asid(root: PhysAddr) -> u32 {
    with_asid_lock(|| {
        let root = root.as_usize();
        if root == 0 {
            return 0;
        }
        for i in 0..ASID_SLOTS {
            if ASID_ROOTS[i].load(Ordering::Relaxed) == root {
                return ASID_VALS[i].load(Ordering::Relaxed);
            }
        }
        0
    })
}

/// Releases a user page-table root's ASID registration.
pub fn release_aspace_asid(root: PhysAddr) {
    with_asid_lock(|| {
        let root = root.as_usize();
        if root == 0 {
            return;
        }
        for i in 0..ASID_SLOTS {
            if ASID_ROOTS[i].load(Ordering::Relaxed) == root {
                let asid = ASID_VALS[i].load(Ordering::Relaxed);
                ASID_ROOTS[i].store(0, Ordering::Relaxed);
                ASID_VALS[i].store(0, Ordering::Relaxed);
                free_asid_locked(asid);
                return;
            }
        }
    })
}

/// Writes the Exception Entry Base Address register (`EENTRY`).
///
/// It also set the Exception Configuration register (`ECFG`) to `VS=0`.
///
/// - ECFG: <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#exception-configuration>
/// - EENTRY: <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#exception-entry-base-address>
///
/// # Safety
///
/// This function is unsafe as it changes the exception handling behavior of the
/// current CPU.
#[inline]
pub unsafe fn write_exception_entry_base(eentry: usize) {
    ecfg::set_vs(0);
    eentry::set_eentry(eentry);
}

/// Writes the Page Walk Controller registers (`PWCL` and `PWCH`).
///
/// # Safety
///
/// This function is unsafe as it changes the page walk configuration such as
/// levels and starting bits.
///
/// - `PWCL`: <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#page-walk-controller-for-lower-half-address-space>
/// - `PWCH`: <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#page-walk-controller-for-higher-half-address-space>
#[inline]
pub unsafe fn write_pwc(pwcl: u32, pwch: u32) {
    unsafe {
        asm!(
            include_asm_macros!(),
            "csrwr {}, LA_CSR_PWCL",
            "csrwr {}, LA_CSR_PWCH",
            in(reg) pwcl,
            in(reg) pwch
        )
    }
}

/// Reads the thread pointer of the current CPU (`$tp`).
///
/// It is used to implement TLS (Thread Local Storage).
#[inline]
pub fn read_thread_pointer() -> usize {
    let tp;
    unsafe { asm!("move {}, $tp", out(reg) tp) };
    tp
}

/// Writes the thread pointer of the current CPU (`$tp`).
///
/// It is used to implement TLS (Thread Local Storage).
///
/// # Safety
///
/// This function is unsafe as it changes the CPU states.
#[inline]
pub unsafe fn write_thread_pointer(tp: usize) {
    unsafe { asm!("move $tp, {}", in(reg) tp) }
}

/// Enables floating-point instructions by setting `EUEN.FPE`.
///
/// - `EUEN`: <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#extended-component-unit-enable>
#[inline]
pub fn enable_fp() {
    loongArch64::register::euen::set_fpe(true);
}

/// Enables LSX extension by setting `EUEN.LSX`.
///
/// - `EUEN`: <https://loongson.github.io/LoongArch-Documentation/LoongArch-Vol1-EN.html#extended-component-unit-enable>
pub fn enable_lsx() {
    loongArch64::register::euen::set_sxe(true);
}

#[cfg(feature = "uspace")]
core::arch::global_asm!(include_asm_macros!(), include_str!("user_copy.S"));

#[cfg(feature = "uspace")]
unsafe extern "C" {
    /// Copies data from source to destination, where addresses may be in user
    /// space. Equivalent to memcpy.
    ///
    /// # Safety
    /// This function is unsafe because it performs raw memory operations.
    ///
    /// # Returns
    /// Returns the number of bytes not copied. This means 0 indicates success,
    /// while a value > 0 indicates failure.
    pub fn user_copy(dst: *mut u8, src: *const u8, size: usize) -> usize;
}
