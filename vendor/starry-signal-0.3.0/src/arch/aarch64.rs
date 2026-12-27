// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use axcpu::uspace::UserContext;

use crate::{SignalSet, SignalStack};

core::arch::global_asm!(
    "
.section .text
.balign 4096
.global signal_trampoline
signal_trampoline:
    mov x8, #139
    svc #0

.fill 4096 - (. - signal_trampoline), 1, 0
"
);

/// Saved trap state not exposed in the user-visible `UContext`.
#[derive(Clone)]
pub struct SavedContext(UserContext);

impl SavedContext {
    pub fn capture(uctx: &UserContext) -> Self {
        Self(uctx.clone())
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        *uctx = self.0.clone();
    }
}

#[repr(C, align(16))]
#[derive(Clone)]
struct MContextPadding([u8; 4096]);

#[repr(C)]
#[derive(Clone)]
pub struct MContext {
    fault_address: u64,
    regs: [u64; 31],
    sp: u64,
    pc: u64,
    pstate: u64,
    __reserved: MContextPadding,
}

impl MContext {
    pub fn new(uctx: &UserContext) -> Self {
        Self {
            fault_address: 0,
            regs: uctx.x,
            sp: uctx.sp,
            pc: uctx.elr,
            pstate: uctx.spsr,
            __reserved: MContextPadding([0; 4096]),
        }
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        uctx.x = self.regs;
        uctx.sp = self.sp;
        uctx.elr = self.pc;
        uctx.spsr = self.pstate;
    }
}

/// Register state stored in the compact handler frame.
#[derive(Clone)]
pub struct CompactMContext {
    mcontext: MContext,
}

impl CompactMContext {
    pub fn new(uctx: &UserContext) -> Self {
        Self {
            mcontext: MContext::new(uctx),
        }
    }

    pub fn restore(&self, uctx: &mut UserContext) {
        self.mcontext.restore(uctx);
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
