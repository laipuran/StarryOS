// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use alloc::{boxed::Box, sync::Arc};

use axsync::Mutex;
use axtask::future::{register_irq_waker, unregister_irq_waker};
use lazy_static::lazy_static;

use super::{
    Tty,
    terminal::ldisc::{self, ProcessMode, TtyConfig, TtyRead, TtyWrite},
};

pub type NTtyDriver = Tty<Console, Console>;

#[derive(Clone, Copy)]
pub struct Console;
impl TtyRead for Console {
    fn read(&mut self, buf: &mut [u8]) -> usize {
        axhal::console::read_bytes(buf)
    }
}
impl TtyWrite for Console {
    fn write(&self, buf: &[u8]) {
        // The UART locks one byte at a time. Serialize TTY buffers without
        // disabling interrupts for the duration of a console write.
        static OUTPUT: Mutex<()> = Mutex::new(());
        let _guard = OUTPUT.lock();
        axhal::console::write_bytes(buf);
    }
}

lazy_static! {
    /// The default TTY device.
    pub static ref N_TTY: Arc<NTtyDriver> = new_n_tty();
}

fn new_n_tty() -> Arc<NTtyDriver> {
    Tty::new(
        Arc::default(),
        TtyConfig {
            reader: Console,
            writer: Console,
            process_mode: if let Some(irq) = axhal::console::irq_num() {
                ProcessMode::External(ldisc::ExternalPoller {
                    register: Box::new(move |waker| register_irq_waker(irq, waker)),
                    unregister: Box::new(move |waker| unregister_irq_waker(irq, waker)),
                })
            } else {
                ProcessMode::Manual
            },
        },
    )
}
