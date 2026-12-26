// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use core::ffi::c_ulong;

use bitflags::bitflags;
use linux_raw_sys::{
    general::{
        __kernel_sighandler_t, __sigrestore_t, SA_NODEFER, SA_ONSTACK, SA_RESETHAND, SA_RESTART,
        SA_SIGINFO, kernel_sigaction,
    },
    signal_macros::sig_ign,
};

use crate::SignalSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultSignalAction {
    /// Terminate the process.
    Terminate,
    /// Ignore the signal.
    Ignore,
    /// Terminate the process and generate a core dump.
    CoreDump,
    /// Stop the process.
    Stop,
    /// Continue the process if stopped.
    Continue,
}

/// Signal action that should be properly handled by the OS.
///
/// See [`SignalManager::check_signals`] for details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalOSAction {
    /// Terminate the process.
    Terminate,
    /// Generate a core dump and terminate the process.
    CoreDump,
    /// Stop the process.
    Stop,
    /// Continue the process if stopped.
    Continue,
    /// A signal handler is pushed into the signal stack. The OS doesn't need to
    /// do anything.
    Handler,
}

bitflags! {
    #[derive(Default, Debug, Clone, Copy)]
    pub struct SignalActionFlags: c_ulong {
        const SIGINFO = SA_SIGINFO as _;
        const NODEFER = SA_NODEFER as _;
        const RESETHAND = SA_RESETHAND as _;
        const RESTART = SA_RESTART as _;
        const ONSTACK = SA_ONSTACK as _;
        const RESTORER = 0x4000000;
    }
}

// FIXME: replace with `kernel_sigaction` after finishing above "TODO"s for `SignalSet`
#[derive(Debug, Clone, Copy)]
#[repr(C)]
#[allow(non_camel_case_types)]
pub struct k_sigaction {
    handler: __kernel_sighandler_t,
    flags: c_ulong,
    restorer: __sigrestore_t,
    pub mask: SignalSet,
}

#[derive(Debug, Default, Clone, Copy)]
pub enum SignalDisposition {
    #[default]
    /// Use the default signal action.
    Default,
    /// Ignore the signal.
    Ignore,
    /// Custom signal handler.
    Handler(unsafe extern "C" fn(i32)),
}

/// Signal action. Corresponds to `struct sigaction` in libc.
impl SignalAction {
    /// Returns whether two actions produce the same kernel-visible behavior.
    pub fn same(&self, other: &Self) -> bool {
        let disposition_same = match (&self.disposition, &other.disposition) {
            (SignalDisposition::Default, SignalDisposition::Default) => true,
            (SignalDisposition::Ignore, SignalDisposition::Ignore) => true,
            (SignalDisposition::Handler(a), SignalDisposition::Handler(b)) => {
                (*a as usize) == (*b as usize)
            }
            _ => false,
        };
        self.flags.bits() == other.flags.bits()
            && self.mask.bits() == other.mask.bits()
            && self.restorer.map(|f| f as usize) == other.restorer.map(|f| f as usize)
            && disposition_same
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SignalAction {
    pub flags: SignalActionFlags,
    pub mask: SignalSet,
    pub disposition: SignalDisposition,
    pub restorer: __sigrestore_t,
}

impl From<&SignalAction> for kernel_sigaction {
    fn from(value: &SignalAction) -> Self {
        let sa_handler_kernel = match &value.disposition {
            SignalDisposition::Default => None,
            SignalDisposition::Ignore => sig_ign(),
            SignalDisposition::Handler(handler) => Some(*handler),
        };
        #[cfg(sa_restorer)]
        {
            kernel_sigaction {
                sa_handler_kernel,
                sa_flags: value.flags.bits() as _,
                sa_restorer: value.restorer,
                sa_mask: value.mask.into(),
            }
        }
        #[cfg(not(sa_restorer))]
        {
            kernel_sigaction {
                sa_handler_kernel,
                sa_flags: value.flags.bits() as _,
                sa_mask: value.mask.into(),
            }
        }
    }
}

impl From<SignalAction> for kernel_sigaction {
    fn from(value: SignalAction) -> Self {
        (&value).into()
    }
}

impl From<kernel_sigaction> for SignalAction {
    fn from(value: kernel_sigaction) -> Self {
        let flags = SignalActionFlags::from_bits_truncate(value.sa_flags);
        let disposition = {
            match value.sa_handler_kernel {
                None => {
                    // SIG_DFL
                    SignalDisposition::Default
                }
                Some(h) if h as usize == 1 => {
                    // SIG_IGN
                    SignalDisposition::Ignore
                }
                Some(h) => {
                    // Custom signal handler
                    SignalDisposition::Handler(h)
                }
            }
        };

        #[cfg(sa_restorer)]
        let restorer = if flags.contains(SignalActionFlags::RESTORER) {
            value.sa_restorer
        } else {
            None
        };
        #[cfg(not(sa_restorer))]
        let restorer = None;

        SignalAction {
            flags,
            mask: value.sa_mask.into(),
            disposition,
            restorer,
        }
    }
}
