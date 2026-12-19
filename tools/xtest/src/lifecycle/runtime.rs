use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::process::ExitStatusExt,
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicI32, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use regex::Regex;

pub(crate) mod signals {
    use super::*;

    static LAST: AtomicI32 = AtomicI32::new(0);

    extern "C" fn handler(signum: i32) {
        let _ = LAST.compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst);
    }

    unsafe extern "C" {
        fn signal(signum: i32, handler: Option<extern "C" fn(i32)>) -> Option<extern "C" fn(i32)>;
        fn kill(pid: i32, sig: i32) -> i32;
    }

    pub fn install() {
        unsafe {
            signal(1, Some(handler));
            signal(2, Some(handler));
            signal(15, Some(handler));
        }
    }

    pub fn reset() {
        LAST.store(0, Ordering::SeqCst);
    }

    pub fn received() -> i32 {
        LAST.load(Ordering::SeqCst)
    }

    pub fn send(pid: u32, sig: i32) {
        unsafe {
            kill(pid as i32, sig);
        }
    }
}

pub(crate) fn container_image(root: &Path) -> Result<String> {
    let output = Command::new("bash")
        .current_dir(root)
        .args(["scripts/container.sh", "--print-image"])
        .output()
        .context("reading container image")?;
    ensure!(
        output.status.success(),
        "container image lookup failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn first_line(command: &mut Command) -> Option<String> {
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

pub(crate) fn container_id(image: &str) -> Option<String> {
    let mut command = Command::new("docker");
    command.args(["image", "inspect", "--format", "{{.Id}}", image]);
    let value = first_line(&mut command)?;
    Regex::new(r"^sha256:[0-9a-f]{64}$")
        .unwrap()
        .is_match(&value)
        .then_some(value)
}

pub(super) fn toolchain(root: &Path) -> Result<String> {
    let text = fs::read_to_string(root.join("rust-toolchain.toml"))?;
    let regex = Regex::new(r#"(?m)^channel = "([^"]+)""#).unwrap();
    Ok(regex.captures(&text).context("missing toolchain channel")?[1].to_owned())
}

pub(super) fn resources(timeout: Option<u32>, profile: Option<&str>) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for (key, default) in [
        ("FULL_TIMEOUT", "86400"),
        ("HOSTFWD_PORT", ""),
        ("MEM", "1G"),
        ("SMP", "1"),
    ] {
        let value = if let ("FULL_TIMEOUT", Some(seconds)) = (key, timeout) {
            seconds.to_string()
        } else {
            env::var(key).unwrap_or_else(|_| default.into())
        };
        values.insert(key.into(), value);
    }
    if let Some(profile) = profile {
        values.insert("LTP_PROFILE".into(), profile.into());
    }
    values
}

pub(crate) fn status_code(status: ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}

pub(super) fn elapsed_text(elapsed: Duration) -> String {
    format!("{:.2}s", elapsed.as_secs_f64())
}

pub(crate) const HEARTBEAT_INTERVAL_ENV: &str = "XTEST_HEARTBEAT_INTERVAL_SECS";
const DEFAULT_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);

fn heartbeat_interval() -> Duration {
    match env::var(HEARTBEAT_INTERVAL_ENV) {
        Ok(value) => value
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok())
            .unwrap_or(DEFAULT_HEARTBEAT_INTERVAL),
        Err(_) => DEFAULT_HEARTBEAT_INTERVAL,
    }
}

/// Periodic natural-language progress heartbeat written only to stderr.
///
/// The interval defaults to 30 seconds and can be overridden for tests with
/// `XTEST_HEARTBEAT_INTERVAL_SECS` (positive seconds, fractional allowed).
#[derive(Clone, Debug)]
pub(crate) struct Heartbeat {
    enabled: bool,
    interval: Duration,
    started: Instant,
    next: Instant,
    context: String,
}

impl Heartbeat {
    pub(crate) fn new(enabled: bool, started: Instant, context: impl Into<String>) -> Self {
        let interval = heartbeat_interval();
        Self {
            enabled,
            interval,
            started,
            next: started + interval,
            context: context.into(),
        }
    }

    #[cfg(test)]
    pub(crate) fn disabled() -> Self {
        let started = Instant::now();
        Self {
            enabled: false,
            interval: DEFAULT_HEARTBEAT_INTERVAL,
            started,
            next: started + DEFAULT_HEARTBEAT_INTERVAL,
            context: String::new(),
        }
    }

    pub(crate) fn set_context(&mut self, context: impl Into<String>) {
        self.context = context.into();
    }

    pub(crate) fn tick(&mut self, now: Instant) {
        if !self.enabled || now < self.next {
            return;
        }
        let elapsed = now.saturating_duration_since(self.started);
        eprintln!(
            "心跳：已耗时 {}，当前阶段：{}",
            elapsed_text(elapsed),
            self.context
        );
        self.next = now + self.interval;
    }
}

#[cfg(test)]
pub(crate) fn run_supervised_with(
    mut command: Command,
    deadline: Option<Instant>,
    spawn: impl FnOnce(&mut Command) -> std::io::Result<std::process::Child>,
) -> Result<ExitStatus> {
    ensure!(
        deadline.is_none_or(|end| Instant::now() < end),
        "probe timeout before launch"
    );
    let mut child = spawn(&mut command).context("starting execution")?;
    let mut heartbeat = Heartbeat::disabled();
    supervise_child(&mut child, deadline, &mut heartbeat)
}

fn supervise_child(
    child: &mut Child,
    deadline: Option<Instant>,
    heartbeat: &mut Heartbeat,
) -> Result<ExitStatus> {
    let pid = child.id();
    let mut forwarded = 0;
    let mut kill_after: Option<Instant> = None;
    let mut timed_out = false;
    let result = (|| -> Result<ExitStatus> {
        loop {
            heartbeat.tick(Instant::now());
            if let Some(status) = child.try_wait()? {
                ensure!(!timed_out, "probe timeout");
                return Ok(status);
            }
            timed_out |= deadline.is_some_and(|end| Instant::now() >= end);
            let signal = if timed_out { 15 } else { signals::received() };
            if signal != 0 && signal != forwarded {
                signals::send(pid, signal);
                forwarded = signal;
                kill_after = Some(Instant::now() + Duration::from_secs(15));
            }
            if let Some(deadline) = kill_after
                && Instant::now() >= deadline
            {
                signals::send(pid, 9);
                kill_after = None;
            }
            thread::sleep(Duration::from_millis(20));
        }
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

pub(crate) const PROCESS_LOG: &str = "process.log";

fn tee_output<R: Read>(
    mut source: Option<R>,
    log: &Mutex<File>,
    verbose: bool,
) -> std::io::Result<()> {
    let Some(source) = source.as_mut() else {
        return Ok(());
    };
    let mut buffer = [0u8; 8192];
    let mut echo = verbose;
    let mut echo_error = None;
    loop {
        let read = source.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        log.lock()
            .map_err(|_| std::io::Error::other("process log lock poisoned"))?
            .write_all(chunk)?;
        if echo {
            let mut terminal = std::io::stderr().lock();
            let result = terminal.write_all(chunk).and_then(|()| terminal.flush());
            if let Err(error) = result {
                echo = false;
                echo_error = Some(error);
            }
        }
    }
    match echo_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

pub(crate) struct ChildReaders {
    handles: Vec<JoinHandle<io::Result<()>>>,
}

impl ChildReaders {
    pub(crate) fn finish(mut self) -> Result<()> {
        for handle in self.handles.drain(..) {
            match handle.join() {
                Ok(result) => result?,
                Err(_) => anyhow::bail!("process output reader panicked"),
            }
        }
        Ok(())
    }
}

impl Drop for ChildReaders {
    fn drop(&mut self) {
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

/// Spawn a child whose stdout/stderr are always archived to `log`; with
/// `verbose` the same bytes are also streamed to stderr in real time.
pub(crate) fn spawn_logged_child(
    command: &mut Command,
    log: File,
    verbose: bool,
    context: &str,
    spawn: impl FnOnce(&mut Command) -> io::Result<Child>,
) -> Result<(Child, Option<ChildReaders>)> {
    if verbose {
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = spawn(command).with_context(|| format!("starting {context}"))?;
        let log = Arc::new(Mutex::new(log));
        let mut handles = Vec::new();
        if let Some(stdout) = child.stdout.take() {
            let log = Arc::clone(&log);
            handles.push(thread::spawn(move || tee_output(Some(stdout), &log, true)));
        }
        if let Some(stderr) = child.stderr.take() {
            let log = Arc::clone(&log);
            handles.push(thread::spawn(move || tee_output(Some(stderr), &log, true)));
        }
        Ok((child, Some(ChildReaders { handles })))
    } else {
        command.stdout(log.try_clone()?).stderr(log);
        let child = spawn(command).with_context(|| format!("starting {context}"))?;
        Ok((child, None))
    }
}

pub(crate) fn run_logged(
    mut command: Command,
    log_path: &Path,
    append: bool,
    verbose: bool,
    deadline: Option<Instant>,
    mut heartbeat: Heartbeat,
    spawn: impl FnOnce(&mut Command) -> io::Result<Child>,
) -> Result<ExitStatus> {
    ensure!(
        deadline.is_none_or(|end| Instant::now() < end),
        "probe timeout before launch"
    );
    let mut open = fs::OpenOptions::new();
    open.write(true).append(append);
    if append {
        open.create(true);
    } else {
        open.create_new(true);
    }
    let log = open
        .open(log_path)
        .with_context(|| format!("creating process log {}", log_path.display()))?;
    let context = format!("execution; process log: {}", log_path.display());
    let (mut child, readers) = spawn_logged_child(&mut command, log, verbose, &context, spawn)?;
    let result = supervise_child(&mut child, deadline, &mut heartbeat);
    let readers_result = match readers {
        Some(readers) => readers.finish(),
        None => Ok(()),
    };
    match (result, readers_result) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(status), Ok(())) => Ok(status),
    }
}

pub(super) fn last_nonempty_line(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

pub(super) fn interrupted() -> Option<i32> {
    let signal = signals::received();
    (signal != 0).then(|| 128 + signal)
}
