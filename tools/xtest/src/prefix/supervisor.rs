use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read},
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};

const POLL_INTERVAL: Duration = Duration::from_millis(10);
// container.sh stops Docker twice around shutting down its client (5s + 1s + 5s).
const TERM_GRACE: Duration = Duration::from_secs(15);
const KILL_WAIT: Duration = Duration::from_secs(2);
const ESRCH: i32 = 3;

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

pub(super) fn run(
    command: &mut Command,
    log: &Path,
    timeout: Duration,
    spawn: impl FnOnce(&mut Command) -> io::Result<Child>,
    on_line: impl FnMut(&str) -> Result<bool>,
) -> Result<()> {
    run_with(command, log, timeout, TERM_GRACE, spawn, on_line, || {
        let signal = crate::lifecycle::signals::received();
        (signal != 0).then_some(signal)
    })
}

fn run_with(
    command: &mut Command,
    log: &Path,
    timeout: Duration,
    grace: Duration,
    spawn: impl FnOnce(&mut Command) -> io::Result<Child>,
    mut on_line: impl FnMut(&str) -> Result<bool>,
    mut cancel: impl FnMut() -> Option<i32>,
) -> Result<()> {
    // A pipe can stay open indefinitely in descendants after the leader exits.
    // Use two independent file offsets; never wait for the last writer to close.
    let file = File::create_new(log).with_context(|| log.display().to_string())?;
    let mut reader = BufReader::new(File::open(log)?);
    command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(file.try_clone()?)
        .stderr(file);
    let mut child = spawn(command).context("starting prefix container")?;
    let started = Instant::now();
    let mut pending = Vec::new();
    let result = (|| {
        let mut exited = None;
        loop {
            if let Some(signal) = cancel() {
                bail!("prefix command cancelled by signal {signal}");
            }
            if started.elapsed() >= timeout {
                bail!("prefix command timed out after {timeout:?} waiting for target");
            }
            // Limit each read so a noisy child cannot starve the deadline.
            let n = (&mut reader)
                .take(64 * 1024)
                .read_until(b'\n', &mut pending)?;
            if pending.last() == Some(&b'\n') || (n == 0 && exited.is_some() && !pending.is_empty())
            {
                let line = String::from_utf8_lossy(&pending);
                if on_line(line.trim_end_matches(['\r', '\n']))? {
                    return Ok(());
                }
                pending.clear();
            }
            if n == 0 {
                if let Some(status) = exited {
                    bail!("prefix command exited before target was recorded ({status})");
                }
                // Read once more after observing exit to include its final write.
                exited = child.try_wait()?;
                if exited.is_none() {
                    thread::sleep(POLL_INTERVAL);
                }
            }
        }
    })();
    match (result, stop_and_reap(&mut child, grace)) {
        (result, Ok(())) => result,
        (Ok(()), Err(error)) => Err(error.context("cleanup failed")),
        (Err(error), Err(cleanup)) => Err(error.context(format!("cleanup failed: {cleanup:#}"))),
    }
}

fn signal(pid: i32, sig: i32) -> io::Result<bool> {
    if unsafe { kill(pid, sig) } == 0 {
        return Ok(true);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ESRCH) {
        return Ok(false);
    }
    Err(error)
}

fn stop_and_reap(child: &mut Child, grace: Duration) -> Result<()> {
    let pid = i32::try_from(child.id())?;
    // Signal the wrapper first, not Docker's client or watchdog: its trap owns
    // the named container. Once it exits, only residual group members remain.
    if child.try_wait()?.is_none() {
        signal(pid, 15)?;
        let deadline = Instant::now() + grace;
        while child.try_wait()?.is_none() && Instant::now() < deadline {
            thread::sleep(POLL_INTERVAL);
        }
    }
    if signal(-pid, 9)? {
        let deadline = Instant::now() + KILL_WAIT;
        while child.try_wait()?.is_none() || signal(-pid, 0)? {
            if Instant::now() >= deadline {
                bail!("prefix process group {pid} still present after SIGKILL");
            }
            thread::sleep(POLL_INTERVAL);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, fs, rc::Rc, time::Duration};

    use tempfile::tempdir;

    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.arg("-c").arg(script);
        command
    }

    fn read_pid(path: &Path) -> u32 {
        for _ in 0..200 {
            if let Ok(text) = fs::read_to_string(path)
                && let Ok(pid) = text.trim().parse::<u32>()
            {
                return pid;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("pid file {} was not written", path.display());
    }

    fn process_alive(pid: u32) -> bool {
        match fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => {
                let state = stat
                    .rsplit_once(')')
                    .and_then(|(_, rest)| rest.split_whitespace().next())
                    .and_then(|state| state.chars().next());
                !matches!(state, Some('Z' | 'X'))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(_) => unsafe { kill(pid as i32, 0) == 0 },
        }
    }

    fn wait_dead(pid: u32) {
        for _ in 0..200 {
            if !process_alive(pid) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!process_alive(pid), "process {pid} survived cleanup");
    }

    #[test]
    fn consumes_complete_lines_live_and_accepts_final_line_target() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("run.log");
        let marker = dir.path().join("marker");
        let script = format!(
            "printf 'first\\n'; while [ ! -f '{}' ]; do sleep 0.02; done; printf 'last'",
            marker.display()
        );
        let mut seen = Vec::new();
        let mut marker_seen = false;
        let result = run_with(
            &mut shell(&script),
            &log,
            Duration::from_secs(5),
            Duration::from_millis(50),
            |command| command.spawn(),
            |line| {
                seen.push(line.to_owned());
                if line == "first" {
                    marker_seen = true;
                    fs::write(&marker, b"seen").context("writing live marker")?;
                }
                Ok(line == "last")
            },
            || None,
        );
        assert!(result.is_ok(), "unexpected error: {result:?}");
        assert!(marker_seen, "first line was not delivered while running");
        assert_eq!(seen, ["first", "last"]);
    }

    #[test]
    fn pretarget_exit_is_an_error_even_with_zero_status() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("run.log");
        let mut seen = Vec::new();
        let result = run_with(
            &mut shell("echo before; exit 0"),
            &log,
            Duration::from_secs(5),
            Duration::from_millis(50),
            |command| command.spawn(),
            |line| {
                seen.push(line.to_owned());
                Ok(false)
            },
            || None,
        );
        let error = result.expect_err("pretarget exit must fail");
        assert!(
            format!("{error:#}").contains("before target"),
            "unexpected error: {error:#}"
        );
        assert_eq!(seen, ["before"]);
    }

    #[test]
    fn timeout_kills_inherited_writer_and_is_bounded() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("run.log");
        let pidfile = dir.path().join("child.pid");
        let script = format!(
            "echo ready; sleep 30 & echo $! > '{}'; wait",
            pidfile.display()
        );
        let started = Instant::now();
        let result = run_with(
            &mut shell(&script),
            &log,
            Duration::from_millis(300),
            Duration::from_millis(100),
            |command| command.spawn(),
            |_| Ok(false),
            || None,
        );
        let error = result.expect_err("idle timeout must fail");
        assert!(
            format!("{error:#}").contains("timed out"),
            "unexpected error: {error:#}"
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "timeout cleanup took {:?}",
            started.elapsed()
        );
        let pid = read_pid(&pidfile);
        wait_dead(pid);
    }

    #[test]
    fn target_stop_kills_term_ignoring_child_and_grandchild() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("run.log");
        let pidfile = dir.path().join("grandchild.pid");
        let script = format!(
            "trap '' TERM; sh -c \"trap '' TERM; echo \\$\\$ > '{}'; sleep 30\" & while [ ! -s \
             '{}' ]; do sleep 0.01; done; echo ready; wait",
            pidfile.display(),
            pidfile.display()
        );
        let started = Instant::now();
        let result = run_with(
            &mut shell(&script),
            &log,
            Duration::from_secs(5),
            Duration::from_millis(100),
            |command| command.spawn(),
            |line| Ok(line == "ready"),
            || None,
        );
        assert!(result.is_ok(), "unexpected error: {result:?}");
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "fallback cleanup took {:?}",
            started.elapsed()
        );
        let pid = read_pid(&pidfile);
        wait_dead(pid);
    }

    #[test]
    fn cancellation_stops_and_reaps_command() {
        let dir = tempdir().unwrap();
        let log = dir.path().join("run.log");
        let armed = Rc::new(Cell::new(false));
        let callback_armed = Rc::clone(&armed);
        let cancel_armed = Rc::clone(&armed);
        let started = Instant::now();
        let result = run_with(
            &mut shell("echo line; sleep 30"),
            &log,
            Duration::from_secs(5),
            Duration::from_millis(100),
            |command| command.spawn(),
            move |line| {
                if line == "line" {
                    callback_armed.set(true);
                }
                Ok(false)
            },
            move || cancel_armed.get().then_some(2),
        );
        let error = result.expect_err("cancellation must fail");
        assert!(
            format!("{error:#}").contains("cancelled by signal 2"),
            "unexpected error: {error:#}"
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "cancellation cleanup took {:?}",
            started.elapsed()
        );
        assert!(armed.get());
    }
}
