// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use axcpu::{GeneralRegisters, uspace::UserContext};

use crate::{SignalSet, SignalStack};

core::arch::global_asm!(
    "
.section .text
.balign 4096
.global signal_trampoline
signal_trampoline:
    li.w    $a7, 139
    syscall 0

.fill 4096 - (. - signal_trampoline), 1, 0
"
);

/// Saved trap state not exposed in the user-visible `UContext`.
#[derive(Clone, Copy)]
pub struct SavedContext(usize);

impl SavedContext {
    pub fn capture(uctx: &UserContext) -> Self {
        Self(uctx.prmd)
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        uctx.prmd = self.0;
    }
}

// Signal delivery and `rt_sigreturn` always move the fixed 32-word general
// register block. A leaf assembly copy avoids the generic `memcpy` call and
// its alignment loop while keeping the copy fully unrolled with immediate
// offsets.
macro_rules! gpr_copy_asm {
    ($($offset:literal),*) => {
        concat!(
            ".section .text\n",
            ".global __signal_copy_gprs\n",
            ".balign 4\n",
            "__signal_copy_gprs:\n",
            $(
                concat!(
                    "ld.d $t0, $a1, ", stringify!($offset), "\n",
                    "st.d $t0, $a0, ", stringify!($offset), "\n",
                ),
            )*
            "jr $ra\n",
        )
    };
}

core::arch::global_asm!(gpr_copy_asm!(
    0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168,
    176, 184, 192, 200, 208, 216, 224, 232, 240, 248
));

unsafe extern "C" {
    fn __signal_copy_gprs(dst: *mut GeneralRegisters, src: *const GeneralRegisters);
}

core::arch::global_asm!(
    ".section .text",
    ".balign 4",
    ".global __signal_store_compact_header",
    "__signal_store_compact_header:",
    ".Lsignal_header_magic: st.d $a1, $a0, 0",
    ".Lsignal_header_saved: st.d $a2, $a0, 8",
    ".Lsignal_header_mask: st.d $a3, $a0, 16",
    ".Lsignal_header_pc: st.d $a4, $a0, 24",
    "li.d $a0, 0",
    "jr $ra",
    ".Lsignal_header_fault:",
    "li.d $a0, 1",
    "jr $ra",
    ".pushsection __ex_table, \"a\"",
    ".balign 8",
    ".quad .Lsignal_header_magic, .Lsignal_header_fault",
    ".quad .Lsignal_header_saved, .Lsignal_header_fault",
    ".quad .Lsignal_header_mask, .Lsignal_header_fault",
    ".quad .Lsignal_header_pc, .Lsignal_header_fault",
    ".popsection",
);

unsafe extern "C" {
    fn __signal_store_compact_header(
        dst: *mut u8,
        magic: usize,
        saved: usize,
        sigmask: usize,
        pc: usize,
    ) -> usize;
}

#[inline(always)]
unsafe fn copy_general_registers(dst: *mut GeneralRegisters, src: *const GeneralRegisters) {
    // SAFETY: both register blocks are valid for 32 words.
    unsafe { __signal_copy_gprs(dst, src) };
}

#[repr(C, align(16))]
#[derive(Clone)]
pub struct MContext {
    sc_pc: u64,
    sc_regs: GeneralRegisters,
    sc_flags: u32,
}

impl MContext {
    pub fn new(uctx: &UserContext) -> Self {
        let mut regs = core::mem::MaybeUninit::<GeneralRegisters>::uninit();
        // SAFETY: every word of the new context is initialized below.
        unsafe {
            copy_general_registers(regs.as_mut_ptr(), &uctx.regs);
            Self {
                sc_pc: uctx.era as _,
                sc_regs: regs.assume_init(),
                sc_flags: 0,
            }
        }
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        uctx.era = self.sc_pc as _;
        // SAFETY: both register blocks are valid for 32 words.
        unsafe { copy_general_registers(&mut uctx.regs, &self.sc_regs) };
    }
}

/// Writes the compact handler frame directly from the live trap context.
///
/// The header and register block match `CompactSignalFrame` byte-for-byte.
pub fn write_compact_frame(
    dst: usize,
    uctx: &UserContext,
    magic: usize,
    sigmask: SignalSet,
    write_user: &mut impl FnMut(usize, &[u8]) -> bool,
) -> bool {
    // SAFETY: the live register block is initialized and bounded by its size.
    let regs = unsafe {
        core::slice::from_raw_parts(
            (&uctx.regs as *const GeneralRegisters).cast::<u8>(),
            core::mem::size_of::<GeneralRegisters>(),
        )
    };
    if !write_user(dst + 32, regs) {
        return false;
    }
    let saved = SavedContext::capture(uctx).0;
    let stored = unsafe {
        __signal_store_compact_header(
            dst as *mut u8,
            magic,
            saved,
            sigmask.bits() as usize,
            uctx.era as usize,
        )
    };
    stored == 0
}

/// Register state stored in the compact handler frame used when the handler
/// does not request `SA_SIGINFO`.
#[repr(C)]
#[derive(Clone)]
pub struct CompactMContext {
    pc: u64,
    regs: GeneralRegisters,
}

impl CompactMContext {
    pub fn new(uctx: &UserContext) -> Self {
        let mut regs = core::mem::MaybeUninit::<GeneralRegisters>::uninit();
        // SAFETY: the helper initializes every word of the new context.
        unsafe {
            copy_general_registers(regs.as_mut_ptr(), &uctx.regs);
            Self {
                pc: uctx.era as _,
                regs: regs.assume_init(),
            }
        }
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        uctx.era = self.pc as _;
        // SAFETY: both register blocks are valid for 32 words.
        unsafe { copy_general_registers(&mut uctx.regs, &self.regs) };
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct UContext {
    pub flags: usize,
    pub link: usize,
    pub stack: SignalStack,
    pub sigmask: SignalSet,
    __unused: [u8; 1024 / 8 - size_of::<SignalSet>()],
    pub mcontext: MContext,
}

impl UContext {
    pub fn new(uctx: &UserContext, sigmask: SignalSet) -> Self {
        Self {
            flags: 0,
            link: 0,
            stack: SignalStack::default(),
            sigmask,
            __unused: [0; 1024 / 8 - size_of::<SignalSet>()],
            mcontext: MContext::new(uctx),
        }
    }
}
