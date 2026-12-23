use axcpu::{GeneralRegisters, uspace::UserContext};

use crate::{SignalSet, SignalStack};

core::arch::global_asm!(
    "
.section .text
.balign 4096
.global signal_trampoline
signal_trampoline:
    li a7, 139
    ecall

.fill 4096 - (. - signal_trampoline), 1, 0
"
);

/// Saved trap state not exposed in the user-visible `UContext`.
#[derive(Clone, Copy)]
pub struct SavedContext(usize);

impl SavedContext {
    pub fn capture(uctx: &UserContext) -> Self {
        debug_assert_eq!(
            core::mem::size_of_val(&uctx.sstatus),
            core::mem::size_of::<usize>()
        );
        Self(uctx.sstatus.bits())
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        // SAFETY: `sstatus::Sstatus` is `#[repr(C)]` with a single `usize`
        // field; capture verifies the size and `bits()`/pointer write preserve
        // the raw register value.
        unsafe {
            core::ptr::write(
                core::ptr::addr_of_mut!(uctx.sstatus).cast::<usize>(),
                self.0,
            );
        }
    }
}

#[repr(C, align(16))]
#[derive(Clone)]
pub struct MContext {
    pub pc: usize,
    regs: GeneralRegisters,
    fpstate: [usize; 66],
}

impl MContext {
    pub fn new(uctx: &UserContext) -> Self {
        Self {
            pc: uctx.sepc,
            regs: uctx.regs,
            fpstate: [0; 66],
        }
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        uctx.sepc = self.pc;
        uctx.regs = self.regs;
    }
}

/// Register state stored in the compact handler frame used when the handler
/// does not request `SA_SIGINFO`.
#[repr(C)]
#[derive(Clone)]
pub struct CompactMContext {
    pc: usize,
    regs: GeneralRegisters,
}

impl CompactMContext {
    pub fn new(uctx: &UserContext) -> Self {
        Self {
            pc: uctx.sepc,
            regs: uctx.regs,
        }
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        uctx.sepc = self.pc;
        uctx.regs = self.regs;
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
