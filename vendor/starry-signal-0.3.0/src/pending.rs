// Modified by Team 又是内核 (2026) from starry-signal 0.3.0 (crates.io).
use alloc::{boxed::Box, collections::vec_deque::VecDeque};
use core::{array, mem::MaybeUninit};

use crate::{SignalInfo, SignalSet};

/// Structure to record pending signals.
pub struct PendingSignals {
    /// The pending signals.
    ///
    /// Note that does not correspond to `pending signals` as described in
    /// Linux. `Pending signals` in Linux refers to the signals that are
    /// delivered but blocked from delivery, while `pending` here refers to any
    /// signal that is delivered and not yet handled.
    pub set: SignalSet,

    /// Signal info of standard signals (1-31).
    info_std: [Option<Box<SignalInfo>>; 32],
    /// Inline storage for the first pending standard signal.
    inline_std: MaybeUninit<SignalInfo>,
    /// Signal number stored in `inline_std`, or zero when unused.
    inline_std_signo: u8,
    /// Signal info queue for real-time signals.
    info_rt: [VecDeque<SignalInfo>; 33],
}

impl Default for PendingSignals {
    fn default() -> Self {
        Self {
            set: SignalSet::default(),
            info_std: Default::default(),
            inline_std: MaybeUninit::uninit(),
            inline_std_signo: 0,
            info_rt: array::from_fn(|_| VecDeque::new()),
        }
    }
}

impl PendingSignals {
    /// Puts a signal into the pending queue.
    ///
    /// Returns `true` if the signal was added, `false` if the signal is
    /// standard and ignored (i.e. already pending).
    pub fn put_signal(&mut self, sig: SignalInfo) -> bool {
        let signo = sig.signo();
        let added = self.set.add(signo);

        if signo.is_realtime() {
            self.info_rt[signo as usize - 32].push_back(sig);
        } else {
            if !added {
                // At most one standard signal can be pending.
                return false;
            }
            if self.inline_std_signo == 0 {
                self.inline_std.write(sig);
                self.inline_std_signo = signo as u8;
            } else {
                self.info_std[signo as usize] = Some(Box::new(sig));
            }
        }
        true
    }

    pub(crate) fn cancel_timer(&mut self, signo: crate::Signo, id: i32) {
        let matches = |sig: &SignalInfo| {
            if sig.code() != linux_raw_sys::general::SI_TIMER {
                return false;
            }
            // SAFETY: SI_TIMER selects this payload. A zero cookie denotes
            // user-supplied siginfo, not a kernel timer notification.
            let timer = unsafe { &sig.0.__bindgen_anon_1.__bindgen_anon_1._sifields._timer };
            timer._tid == id && timer._sys_private != 0
        };
        if signo.is_realtime() {
            let queue = &mut self.info_rt[signo as usize - 32];
            if let Some(index) = queue.iter().position(matches) {
                queue.remove(index);
                if queue.is_empty() {
                    self.set.remove(signo);
                }
            }
        } else if self.inline_std_signo == signo as u8 {
            // SAFETY: the signo tag is set only after the slot is initialized.
            if matches(unsafe { self.inline_std.assume_init_ref() }) {
                self.inline_std_signo = 0;
                self.set.remove(signo);
            }
        } else {
            let slot = &mut self.info_std[signo as usize];
            if slot.as_deref().is_some_and(matches) {
                *slot = None;
                self.set.remove(signo);
            }
        }
    }

    /// Dequeues the next pending signal contained in `mask`, if any.
    pub fn dequeue_signal(&mut self, mask: &SignalSet) -> Option<SignalInfo> {
        self.set.dequeue(mask).and_then(|signo| {
            if signo.is_realtime() {
                let queue = &mut self.info_rt[signo as usize - 32];
                let result = queue.pop_front();
                if !queue.is_empty() {
                    self.set.add(signo);
                }
                result
            } else if self.inline_std_signo == signo as u8 {
                self.inline_std_signo = 0;
                // SAFETY: the signo tag marks an initialized inline slot.
                Some(unsafe { self.inline_std.assume_init_read() })
            } else {
                self.info_std[signo as usize].take().map(|boxed| *boxed)
            }
        })
    }
}
