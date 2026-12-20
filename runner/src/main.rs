use std::{
    ffi::CString,
    fs, io,
    os::unix::{ffi::OsStrExt, process::ExitStatusExt},
    path::Path,
    process::{ExitCode, ExitStatus},
    thread,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(30);
const GRACE: Duration = Duration::from_millis(200);
// A leader handling TERM may still be in kill(-pgid, SIGKILL) for its
// own children. It cannot publish its exit until that syscall returns.
const REAP_LIMIT: Duration = Duration::from_secs(5);
const GROUP_LIMIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(5);

fn signal_group(pid: libc::pid_t, signal: i32) -> io::Result<()> {
    // The child creates its own session before exec, so its PID is its PGID.
    if unsafe { libc::kill(-pid, signal) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn exited(pid: libc::pid_t) -> io::Result<bool> {
    // Keep the leader unreaped until the final group signal.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    if unsafe { libc::waitid(libc::P_PID, pid as _, &mut info, flags) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { info.si_pid() } == pid)
}

fn supervise(pid: libc::pid_t, name: &str, deadline: Instant) -> io::Result<()> {
    loop {
        let due = Instant::now() >= deadline;
        if exited(pid)? {
            if due {
                // The deadline was observed, but the leader may have exited before it.
                println!("TIMEOUT LTP CASE {name}: deadline observed; exit may have raced");
            }
            return Ok(());
        }
        if due {
            return handle_deadline(pid, name);
        }
        thread::sleep(POLL);
    }
}

fn handle_deadline(pid: libc::pid_t, name: &str) -> io::Result<()> {
    println!("TIMEOUT LTP CASE {name}: deadline observed");
    match signal_group(pid, libc::SIGTERM) {
        Err(error) if error.raw_os_error() == Some(libc::ESRCH) => {
            if exited(pid)? {
                // The leader exited after the deadline check but before TERM
                // could be delivered. finish() still reaps it and cleans the
                // session.
                return Ok(());
            }
            Err(error)
        }
        Err(error) => Err(error),
        Ok(()) => {
            thread::sleep(GRACE);
            Ok(())
        }
    }
}

// LTP can move its workers to a new process group with setpgid(). They
// still share the session created by the runner child before exec.
// Return true only after a complete scan finds no remaining members.
fn clean_session(sid: libc::pid_t) -> io::Result<bool> {
    let mut empty = true;
    for entry in fs::read_dir("/proc")? {
        let entry = match entry {
            Ok(entry) => entry,
            // A task vanished during readdir. Require a complete new scan.
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<libc::pid_t>().ok()) else {
            continue;
        };
        if pid <= 1 {
            continue;
        }
        let session = unsafe { libc::getsid(pid) };
        if session < 0 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::ESRCH) {
                continue;
            }
            return Err(err);
        }
        if session == sid {
            empty = false;
            if unsafe { libc::kill(pid, libc::SIGKILL) } < 0 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() != Some(libc::ESRCH) {
                    return Err(err);
                }
            }
        }
    }
    Ok(empty)
}

fn drain_group(pid: libc::pid_t, kill: io::Result<()>) -> io::Result<()> {
    if let Err(error) = kill {
        if error.raw_os_error() != Some(libc::ESRCH) {
            return Err(error);
        }
    }
    let deadline = Instant::now() + GROUP_LIMIT;
    loop {
        let due = Instant::now() >= deadline;
        match signal_group(pid, 0) {
            Err(e) if e.raw_os_error() == Some(libc::ESRCH) => {
                if clean_session(pid)? {
                    return Ok(());
                }
                if due {
                    return Err(io::Error::other("session cleanup incomplete"));
                }
            }
            Err(e) => return Err(e),
            Ok(()) => {
                if due {
                    return Err(io::Error::other("group still present"));
                }
                // A dead leader may have interrupted the first group delivery.
                if let Err(e) = signal_group(pid, libc::SIGKILL) {
                    if e.raw_os_error() != Some(libc::ESRCH) {
                        return Err(e);
                    }
                }
            }
        }
        thread::sleep(POLL);
    }
}

fn finish(pid: libc::pid_t, name: &str) -> io::Result<()> {
    let kill = signal_group(pid, libc::SIGKILL);
    // If the leader is still handling TERM, do not depend on it to finish
    // killing workers in other groups before we can reap it.
    if !exited(pid)? {
        clean_session(pid)?;
    }
    let deadline = Instant::now() + REAP_LIMIT;
    let status = loop {
        let due = Instant::now() >= deadline;
        let mut raw = 0;
        let waited = unsafe { libc::waitpid(pid, &mut raw, libc::WNOHANG) };
        if waited < 0 {
            return Err(io::Error::last_os_error());
        }
        if waited == pid {
            break ExitStatus::from_raw(raw);
        }
        if due {
            return Err(io::Error::other("leader not reaped"));
        }
        thread::sleep(POLL);
    };
    let cleanup = drain_group(pid, kill);
    // Publish the reaped leader status only after the case's group and session
    // are clean. On cleanup error still report the real status once before
    // propagating the error so the suite stops and later output is not dropped.
    let code = status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap());
    println!("FAIL LTP CASE {name} : {code}");
    cleanup
}

fn run(path: &Path, name: &str) -> io::Result<()> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    let argv = [path.as_ptr(), std::ptr::null()];
    let deadline = Instant::now() + LIMIT;
    println!("RUN LTP CASE {name}");
    // Command::spawn waits for exec. Start supervision immediately after fork
    // instead, and only use async-signal-safe operations in the child.
    let pid = unsafe { libc::fork() };
    if pid < 0 {
        return Err(io::Error::last_os_error());
    }
    if pid == 0 {
        unsafe {
            if libc::setsid() < 0 {
                let msg = b"LTP runner: setsid failed\n";
                libc::write(2, msg.as_ptr().cast(), msg.len());
                libc::_exit(126);
            }
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
            libc::execv(path.as_ptr(), argv.as_ptr());
            let missing = *libc::__errno_location() == libc::ENOENT;
            let msg = b"LTP exec failed\n";
            libc::write(2, msg.as_ptr().cast(), msg.len());
            libc::_exit(if missing { 127 } else { 126 });
        }
    }
    let result = supervise(pid, name, deadline);
    if result.is_err() {
        // Session creation may not have completed yet.
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    finish(pid, name)?;
    result
}

fn suite() -> io::Result<()> {
    let mut paths = fs::read_dir("ltp/testcases/bin")?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort_unstable();
    let profile = std::env::var_os("LTP_PROFILE").as_deref() == Some("contest".as_ref());
    let selected = include_str!("../contest.txt").lines().collect::<Vec<_>>();
    if profile {
        eprintln!("LTP profile: contest ({} requested)", selected.len());
    }
    let mut ran = 0;
    for path in paths {
        let name = path.file_name().unwrap();
        if name.as_bytes().starts_with(b".") || !fs::metadata(&path)?.is_file() {
            continue;
        }
        let name = name
            .to_str()
            .ok_or_else(|| io::Error::other("invalid case name"))?;
        if profile && selected.binary_search(&name).is_err() {
            continue;
        }
        run(&path, name).map_err(|e| io::Error::other(format!("{name}: {e}")))?;
        ran += 1;
    }
    if profile {
        eprintln!(
            "LTP profile: contest ({ran} executed, {} requested)",
            selected.len()
        );
    }
    if ran == 0 {
        return Err(io::Error::other(
            "no matching regular files in LTP directory",
        ));
    }
    Ok(())
}

fn main() -> ExitCode {
    match suite() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("LTP runner: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadline_term_esrch_with_exited_leader_is_race() {
        let pid = unsafe { libc::fork() };
        if pid == 0 {
            unsafe { libc::_exit(0) };
        }
        assert!(pid > 0, "fork failed: {}", io::Error::last_os_error());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !exited(pid).unwrap() {
            assert!(Instant::now() < deadline, "child did not exit");
            thread::sleep(POLL);
        }
        // The child does not own process group pid, so TERM returns ESRCH.
        let handled = handle_deadline(pid, "race");
        let cleaned = finish(pid, "race");
        assert!(handled.is_ok(), "{handled:?}");
        assert!(cleaned.is_ok(), "{cleaned:?}");
        let mut raw = 0;
        assert_eq!(unsafe { libc::waitpid(pid, &mut raw, libc::WNOHANG) }, -1);
        assert_eq!(
            io::Error::last_os_error().raw_os_error(),
            Some(libc::ECHILD)
        );
    }

    #[test]
    fn deadline_term_esrch_with_live_leader_is_error() {
        let pid = unsafe { libc::fork() };
        if pid == 0 {
            unsafe {
                loop {
                    libc::pause();
                }
            }
        }
        assert!(pid > 0, "fork failed: {}", io::Error::last_os_error());
        // The child is alive and does not own process group pid, so TERM is ESRCH.
        let result = handle_deadline(pid, "alive");
        let alive = exited(pid);
        unsafe { libc::kill(pid, libc::SIGKILL) };
        let mut raw = 0;
        assert_eq!(unsafe { libc::waitpid(pid, &mut raw, 0) }, pid);
        let error = result.expect_err("ESRCH without exit must not be swallowed");
        assert_eq!(error.raw_os_error(), Some(libc::ESRCH));
        assert!(!alive.unwrap());
    }
}
