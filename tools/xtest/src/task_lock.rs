use std::{
    env,
    fs::{self, File},
    io,
    os::{fd::AsRawFd, raw::c_int},
    path::Path,
};

use anyhow::{Context, Result, anyhow};

const LOCK_SH: c_int = 1;
const LOCK_EX: c_int = 2;
const LOCK_NB: c_int = 4;

unsafe extern "C" {
    fn flock(fd: c_int, operation: c_int) -> c_int;
}

fn lock(file: &File, operation: c_int, nonblocking: bool) -> Result<bool> {
    loop {
        if unsafe { flock(file.as_raw_fd(), operation) } == 0 {
            return Ok(true);
        }
        let error = io::Error::last_os_error();
        if error.kind() == io::ErrorKind::Interrupted {
            continue;
        }
        if nonblocking && error.kind() == io::ErrorKind::WouldBlock {
            return Ok(false);
        }
        return Err(error.into());
    }
}

fn busy(root: &Path) -> anyhow::Error {
    let detail = fs::read_to_string(root.join("target/.xtest-task-info"))
        .unwrap_or_else(|_| "another build/test task".into());
    anyhow!("Worktree busy: {} holds {}", detail.trim(), root.display())
}

fn fresh_token() -> Result<String> {
    let uuid = fs::read_to_string("/proc/sys/kernel/random/uuid")?;
    Ok(uuid.trim().replace('-', ""))
}

pub struct TaskLock {
    _root: File,
    pub token: String,
}

impl TaskLock {
    pub fn acquire(root: &Path, name: &str) -> Result<Self> {
        let inherited = env::var("XTEST_TASK")
            .ok()
            .filter(|value| !value.is_empty());
        Self::acquire_with(root, name, inherited)
    }

    fn acquire_with(root: &Path, name: &str, inherited: Option<String>) -> Result<Self> {
        let root = root
            .canonicalize()
            .with_context(|| root.display().to_string())?;
        let gate = File::open(root.join("scripts"))?;
        if inherited.is_some() {
            lock(&gate, LOCK_EX, false)?;
        } else if !lock(&gate, LOCK_EX | LOCK_NB, true)? {
            return Err(busy(&root));
        }
        let root_file = File::open(&root)?;
        let token = if lock(&root_file, LOCK_EX | LOCK_NB, true)? {
            let token = fresh_token()?;
            let target = root.join("target");
            fs::create_dir_all(&target)?;
            fs::write(target.join(".xtest-task"), &token)?;
            fs::write(
                target.join(".xtest-task-info"),
                format!("{name} pid={}", std::process::id()),
            )?;
            token
        } else {
            let Some(token) = inherited else {
                return Err(busy(&root));
            };
            let owner = fs::read_to_string(root.join("target/.xtest-task")).unwrap_or_default();
            if owner != token {
                return Err(busy(&root));
            }
            token
        };
        // Keep the shared lease alive for the lifetime of this process. Every
        // nested command joins by token or inherits the open descriptor.
        lock(&root_file, LOCK_SH, false)?;
        drop(gate);
        Ok(Self {
            _root: root_file,
            token,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("scripts")).unwrap();
        tmp
    }

    #[test]
    fn nested_token_joins_and_stale_token_cannot_join_active_task() -> Result<()> {
        let root = fixture();
        let first = TaskLock::acquire_with(root.path(), "first", None)?;
        let nested = TaskLock::acquire_with(root.path(), "nested", Some(first.token.clone()))?;
        assert_eq!(nested.token, first.token);
        assert!(TaskLock::acquire_with(root.path(), "competitor", None).is_err());
        let stale = TaskLock::acquire_with(root.path(), "stale", Some("0".repeat(32))).is_err();
        assert!(stale);
        drop(nested);
        drop(first);
        let fresh = TaskLock::acquire_with(root.path(), "next", Some("0".repeat(32)))?;
        assert_ne!(fresh.token, "0".repeat(32));
        Ok(())
    }
}
