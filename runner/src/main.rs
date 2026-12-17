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
const CLEANUP: Duration = Duration::from_secs(2);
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
            println!("TIMEOUT LTP CASE {name}: deadline observed");
            signal_group(pid, libc::SIGTERM)?;
            thread::sleep(GRACE);
            return Ok(());
        }
        thread::sleep(POLL);
    }
}

fn finish(pid: libc::pid_t, name: &str) -> io::Result<()> {
    let kill = signal_group(pid, libc::SIGKILL);
    let deadline = Instant::now() + CLEANUP;
    loop {
        let mut raw = 0;
        let waited = unsafe { libc::waitpid(pid, &mut raw, libc::WNOHANG) };
        if waited < 0 {
            return Err(io::Error::last_os_error());
        }
        if waited == pid {
            let status = ExitStatus::from_raw(raw);
            let code = status
                .code()
                .unwrap_or_else(|| 128 + status.signal().unwrap());
            println!("FAIL LTP CASE {name} : {code}");
            break;
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other("leader not reaped"));
        }
        thread::sleep(POLL);
    }
    if let Err(error) = kill {
        if error.raw_os_error() != Some(libc::ESRCH) {
            return Err(error);
        }
    }
    let deadline = Instant::now() + CLEANUP;
    loop {
        match signal_group(pid, 0) {
            Err(e) if e.raw_os_error() == Some(libc::ESRCH) => return Ok(()),
            Err(e) => return Err(e),
            Ok(()) if Instant::now() >= deadline => {
                return Err(io::Error::other("group still present"));
            }
            Ok(()) => {
                // A dead leader may have interrupted the first group delivery.
                if let Err(e) = signal_group(pid, libc::SIGKILL) {
                    if e.raw_os_error() != Some(libc::ESRCH) {
                        return Err(e);
                    }
                }
                thread::sleep(POLL);
            }
        }
    }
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
