// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
//! ArceOS filesystem module.
//!
//! Provides high-level filesystem operations built on top of the VFS layer,
//! including file I/O with page caching, directory traversal, and
//! `std::fs`-like APIs.

#![cfg_attr(all(not(test), not(doc)), no_std)]
#![feature(doc_cfg)]
#![allow(clippy::new_ret_no_self)]

extern crate alloc;

#[macro_use]
extern crate log;

use alloc::vec::Vec;

use axdriver::{AxBlockDevice, AxDeviceContainer, prelude::*};
use axfs_ng_vfs::{Filesystem, VfsResult};
use spin::{Mutex, Once};

mod fs;

mod highlevel;
pub use highlevel::*;

static EXTRA_BLOCK_DEVICES: Once<Mutex<Vec<AxBlockDevice>>> = Once::new();

/// Initializes the root filesystem and retains the remaining block devices.
pub fn init_filesystems(mut block_devs: AxDeviceContainer<AxBlockDevice>) {
    info!("Initialize filesystem subsystem...");

    // MMIO and PCI can enumerate the same root and partitioned data disks
    // in opposite orders. Prefer a whole-disk ext superblock when present.
    #[cfg(feature = "ext4")]
    if block_devs.len() > 1 {
        let root = block_devs.iter_mut().rposition(|dev| {
            let mut sector = [0; 512];
            dev.block_size() == sector.len()
                && dev.num_blocks() > 2
                && dev.read_block(2, &mut sector).is_ok()
                && sector[56..58] == [0x53, 0xef]
        });
        if let Some(index) = root {
            block_devs[index..].rotate_left(1);
        }
    }
    let dev = block_devs.take_one().expect("No block device found!");
    info!("  use block device 0: {:?}", dev.device_name());

    let fs = fs::new_default(dev).expect("Failed to initialize filesystem");
    info!("  filesystem type: {:?}", fs.name());

    let mp = axfs_ng_vfs::Mountpoint::new_root(&fs);
    ROOT_FS_CONTEXT.call_once(|| FsContext::new(mp.root_location()));

    let mut extra_devices = Vec::new();
    while let Some(dev) = block_devs.take_one() {
        extra_devices.push(dev);
    }
    extra_devices.reverse();
    EXTRA_BLOCK_DEVICES.call_once(|| Mutex::new(extra_devices));
}

/// Takes block devices that were not selected for the root filesystem.
///
/// The returned devices preserve the order in which the drivers discovered them.
pub fn take_extra_block_devices() -> Vec<AxBlockDevice> {
    EXTRA_BLOCK_DEVICES
        .get()
        .map(|devices| core::mem::take(&mut *devices.lock()))
        .unwrap_or_default()
}

/// Creates a VFAT filesystem over a block-device partition.
#[cfg(feature = "fat")]
pub fn new_vfat_partition(
    dev: alloc::sync::Arc<axsync::Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
) -> VfsResult<Filesystem> {
    fs::new_vfat_partition(dev, start_block, num_blocks)
}
