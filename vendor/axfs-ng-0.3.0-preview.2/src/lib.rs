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

/// Initializes the filesystem subsystem using the first available block device.
pub fn init_filesystems(mut block_devs: AxDeviceContainer<AxBlockDevice>) {
    info!("Initialize filesystem subsystem...");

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
