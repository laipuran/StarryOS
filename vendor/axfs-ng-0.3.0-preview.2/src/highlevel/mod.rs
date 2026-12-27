// Modified by Team 又是内核 (2026) from axfs-ng 0.3.0-preview.2 (crates.io).
mod file;
mod fs;

pub use file::*;
#[cfg(feature = "ext4")]
pub(crate) use file::invalidate_reopen_cache_key;
pub use fs::*;
