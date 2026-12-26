//! Small task-local directory cache for the direct tmpfs leaf syscall paths.

use alloc::{string::String, sync::Arc};

use axfs_ng_vfs::Location;
use axtask::current;
use kspin::SpinNoPreempt;

use crate::pseudofs::MemoryNode;

struct Entry {
    tid: u64,
    generation: u64,
    parent_path: String,
    parent: Location,
    node: Arc<MemoryNode>,
}

static CACHE: SpinNoPreempt<Option<Entry>> = SpinNoPreempt::new(None);

fn split(path: &str) -> Option<(&str, &str)> {
    if !path.starts_with('/') {
        return None;
    }
    let slash = path.rfind('/')?;
    let name = &path[slash + 1..];
    if name.is_empty() {
        return None;
    }
    let parent = if slash == 0 { "/" } else { &path[..slash] };
    Some((parent, name))
}

fn current_task_key() -> u64 {
    current().id().as_u64()
}

/// Returns the cached direct-tmpfs parent and leaf name when the parent path
/// and namespace topology are unchanged for the current task.
pub(crate) fn lookup(path: &str) -> Option<(Arc<MemoryNode>, Location, &str)> {
    let (parent_path, name) = split(path)?;
    let guard = CACHE.lock();
    let entry = guard.as_ref()?;
    if entry.tid != current_task_key()
        || entry.generation != axfs_ng_vfs::namespace_generation()
        || entry.parent_path != parent_path
    {
        return None;
    }
    Some((entry.node.clone(), entry.parent.clone(), name))
}

pub(crate) fn install(path: &str, parent: &Location, node: Arc<MemoryNode>) {
    let Some((parent_path, _)) = split(path) else {
        return;
    };
    *CACHE.lock() = Some(Entry {
        tid: current_task_key(),
        generation: axfs_ng_vfs::namespace_generation(),
        parent_path: String::from(parent_path),
        parent: parent.clone(),
        node,
    });
}
