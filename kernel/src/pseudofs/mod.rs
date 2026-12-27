// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
//! Basic virtual filesystem support
//!
//! LA interpreter: third_party/musl-1.2.5.tar.gz (MIT; see COPYRIGHT).
//! musl-sched.patch from Buildroot 0437884e enables four Linux scheduler syscall wrappers.

pub mod dev;
mod device;
mod dir;
mod file;
mod fs;
mod proc;
mod tmp;

use alloc::{format, sync::Arc};

use axerrno::LinuxResult;
use axfs::{FS_CONTEXT, FsContext};
use axfs_ng_vfs::{
    DirNodeOps, FileNodeOps, Filesystem, NodePermission, WeakDirEntry,
    path::{Path, PathBuf},
};
pub use tmp::MemoryFs;
pub(crate) use tmp::MemoryNode;

pub use self::{device::*, dir::*, file::*, fs::*};

/// A callback that builds a `Arc<dyn DirNodeOps>` for a given
/// `WeakDirEntry`.
pub type DirMaker = Arc<dyn Fn(WeakDirEntry) -> Arc<dyn DirNodeOps> + Send + Sync>;

/// An enum containing either a directory ([`DirMaker`]) or a file (`Arc<dyn
/// FileNodeOps>`).
#[derive(Clone)]
pub enum NodeOpsMux {
    /// A directory node.
    Dir(DirMaker),
    /// A file node.
    File(Arc<dyn FileNodeOps>),
}

impl From<DirMaker> for NodeOpsMux {
    fn from(maker: DirMaker) -> Self {
        Self::Dir(maker)
    }
}

impl<T: FileNodeOps> From<Arc<T>> for NodeOpsMux {
    fn from(ops: Arc<T>) -> Self {
        Self::File(ops)
    }
}

const DIR_PERMISSION: NodePermission = NodePermission::from_bits_truncate(0o755);

// Linux ABI capabilities that are actually implemented by this kernel. LTP's
// kernel config probe only evaluates the symbols it asks for; unsupported
// features stay undefined so their tests report TCONF instead of TBROK.
const LINUX_KCONFIG: &str = concat!(
    "# StarryOS Linux ABI capability declarations\n",
    "CONFIG_BSD_PROCESS_ACCT=y\n",
    "CONFIG_BSD_PROCESS_ACCT_V3=y\n",
    "CONFIG_EVENTFD=y\n",
);

fn mount_at(fs: &FsContext, path: &str, mount_fs: Filesystem) -> LinuxResult<()> {
    if fs.resolve(path).is_err() {
        fs.create_dir(path, DIR_PERMISSION)?;
    }
    fs.resolve(path)?.mount(&mount_fs)?;
    info!("Mounted {} at {}", mount_fs.name(), path);
    Ok(())
}

/// Mount all filesystems
pub fn mount_all() -> LinuxResult<()> {
    info!("Initialize pseudofs...");

    let fs = FS_CONTEXT.lock();
    for path in [
        "/bin", "/usr", "/usr/bin", "/root", "/etc", "/var", "/var/tmp",
    ] {
        if fs.resolve(path).is_err() {
            fs.create_dir(path, DIR_PERMISSION)?;
        }
    }

    if fs.resolve("/boot").is_err() {
        fs.create_dir("/boot", DIR_PERMISSION)?;
    }
    fs.write(
        format!("/boot/config-{}", crate::config::UTS_RELEASE),
        LINUX_KCONFIG,
    )?;

    mount_at(&fs, "/dev", dev::new_devfs())?;
    mount_at(&fs, "/dev/shm", tmp::MemoryFs::new())?;
    mount_at(&fs, "/tmp", tmp::MemoryFs::new())?;
    // Use a bounded in-memory scratch filesystem for /var/tmp as well; the
    // official workload writes temporary files here and tmpfs semantics are
    // valid for ephemeral scratch space while keeping usage bounded.
    mount_at(
        &fs,
        "/var/tmp",
        tmp::MemoryFs::with_limit_direct(Some(256 * 1024 * 1024)),
    )?;
    #[cfg(target_arch = "loongarch64")]
    {
        // Keep the LP64D interpreter independent of the active /lib tree.
        const MUSL: &str = "/lib64/ld-musl-loongarch-lp64d.so.1";
        mount_at(&fs, "/lib64", tmp::MemoryFs::new())?;
        fs.write(
            MUSL,
            include_bytes!(concat!(env!("OUT_DIR"), "/ld-musl-loongarch-lp64d.so.1")),
        )?;
        let loader = fs.resolve(MUSL)?;
        loader.update_metadata(axfs_ng_vfs::MetadataUpdate {
            mode: Some(NodePermission::from_bits_truncate(0o755)),
            ..Default::default()
        })?;
        fs.symlink(
            "ld-musl-loongarch-lp64d.so.1",
            "/lib64/ld-musl-loongarch64.so.1",
        )?;
    }
    mount_at(&fs, "/proc", proc::new_procfs())?;

    mount_at(&fs, "/sys", tmp::MemoryFs::new())?;
    let mut path = PathBuf::new();
    for comp in Path::new("/sys/class/graphics/fb0/device").components() {
        path.push(comp.as_str());
        if fs.resolve(&path).is_err() {
            fs.create_dir(&path, DIR_PERMISSION)?;
        }
    }
    path.push("subsystem");
    fs.symlink("whatever", &path)?;
    drop(fs);

    #[cfg(feature = "dev-log")]
    dev::bind_dev_log().expect("Failed to bind /dev/log");

    Ok(())
}
