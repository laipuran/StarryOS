// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
use axdriver::AxBlockDevice;
use axfs_ng_vfs::{Filesystem, VfsResult};

cfg_if::cfg_if! {
    if #[cfg(feature = "ext4")] {
        pub(crate) mod ext4;
        type DefaultFilesystem = ext4::Ext4Filesystem;
    } else if #[cfg(feature = "fat")] {
        type DefaultFilesystem = fat::FatFilesystem;
    } else {
        struct DefaultFilesystem;
        impl DefaultFilesystem {
            pub fn new(_dev: AxBlockDevice) -> VfsResult<Filesystem> {
                panic!("No filesystem feature enabled");
            }
        }
    }
}

#[cfg(feature = "fat")]
mod fat;

pub fn new_default(dev: AxBlockDevice) -> VfsResult<Filesystem> {
    DefaultFilesystem::new(dev)
}

#[cfg(feature = "fat")]
pub fn new_vfat_partition(
    dev: alloc::sync::Arc<axsync::Mutex<AxBlockDevice>>,
    start_block: u64,
    num_blocks: u64,
) -> VfsResult<Filesystem> {
    fat::FatFilesystem::new_partition(dev, start_block, num_blocks)
}
