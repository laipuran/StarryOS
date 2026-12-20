//! Cross-worktree VM admission backed by advisory file locks in a shared directory.
//!
//! Cooperative schedulers in different worktrees open the same directory. Admission is
//! serialized by an exclusive gate lock; each live VM holds a locked marker file until the
//! lease is dropped or the owning process exits. Because the kernel releases `flock` locks
//! on exit, leftover marker files never keep a resource reserved.
//!
//! Limitations: port leases only exclude cooperating processes and probe that both TCP and
//! UDP are bindable at acquisition time. A non-cooperating process can still bind a leased
//! port after the probe and before QEMU starts.

use std::{
    collections::HashMap,
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Seek, SeekFrom, Write},
    net::{Ipv4Addr, TcpListener, UdpSocket},
    os::{fd::AsRawFd, raw::c_int, unix::process::CommandExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const F_GETFD: c_int = 1;
const F_SETFD: c_int = 2;
const FD_CLOEXEC: c_int = 1;
const XTEST_CONTAINER_PARENT_PID: &str = "XTEST_CONTAINER_PARENT_PID";
const XTEST_CONTAINER_LEASE_FDS: &str = "XTEST_CONTAINER_LEASE_FDS";

unsafe extern "C" {
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
}

fn set_cloexec(fd: c_int, cloexec: bool) -> io::Result<()> {
    let flags = unsafe { fcntl(fd, F_GETFD) };
    if flags < 0 {
        return Err(io::Error::last_os_error());
    }
    let desired = if cloexec {
        flags | FD_CLOEXEC
    } else {
        flags & !FD_CLOEXEC
    };
    if desired != flags && unsafe { fcntl(fd, F_SETFD, desired) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// First automatic host-forward port, matching `scripts/run_evidence.py`.
pub const DEFAULT_LA_FORWARD_PORT: u16 = 5555;
/// Remaining automatic host-forward ports, matching `scripts/run_evidence.py`.
pub const AUTO_LA_FORWARD_PORT_START: u16 = 20_000;
pub const AUTO_LA_FORWARD_PORT_END: u16 = 65_535;

static NEXT_MARKER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn memory_bytes(memory: &str) -> anyhow::Result<u64> {
    let pattern = regex::Regex::new(r"(?i)^([0-9]+(?:\.[0-9]+)?)([KMGTPE]?)(?:i?B)?$")?;
    let parts = pattern
        .captures(memory.trim())
        .ok_or_else(|| anyhow::anyhow!("invalid MEM={memory}"))?;
    let unit = parts[2].to_ascii_uppercase();
    let power = if unit.is_empty() {
        0
    } else {
        "KMGTPE".find(&unit).unwrap() + 1
    };
    let bytes = parts[1].parse::<f64>()? * 1024_f64.powi(power as i32);
    anyhow::ensure!(
        bytes >= 1. && bytes < u64::MAX as f64,
        "invalid MEM={memory}"
    );
    Ok(bytes as u64)
}

const DEFAULT_HOST_RESOURCE_DIR: &str = "/tmp/opencode/starryos-xtest-resources";

/// Test and isolated-debug override for the shared admission directory.
///
/// Production commands use the cross-worktree default unless this variable is
/// explicitly set; integration fixtures always point it at a private temporary
/// directory so simulated VMs never contend with real experiments.
const RESOURCE_DIR_ENV: &str = "XTEST_RESOURCE_DIR";

pub(crate) fn host_pool() -> anyhow::Result<ResourcePool> {
    let dir = std::env::var_os(RESOURCE_DIR_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_HOST_RESOURCE_DIR));
    host_pool_at(dir)
}

pub(crate) fn host_pool_at(dir: impl Into<PathBuf>) -> anyhow::Result<ResourcePool> {
    let min = std::env::var("TEST_MIN_MEM_GIB").unwrap_or_else(|_| "2".into());
    let floor = min.parse::<f64>()? * (1u64 << 30) as f64;
    anyhow::ensure!(
        floor >= 1. && floor < u64::MAX as f64,
        "invalid TEST_MIN_MEM_GIB"
    );
    Ok(ResourcePool::open(
        dir,
        ResourceConfig::new(floor as u64, 64)?,
    )?)
}

fn try_flock_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(fs::TryLockError::WouldBlock) => Ok(false),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}

fn config_error(message: impl Into<String>) -> ResourceError {
    ResourceError::Configuration(message.into())
}

fn path_error(action: &str, path: &Path, error: io::Error) -> ResourceError {
    config_error(format!("{action} {}: {error}", path.display()))
}

/// Host memory query used by [`ResourcePool`].
pub trait MemorySource: Send + Sync {
    /// MemAvailable in bytes, analogous to `scripts/test-shards.py`.
    fn available_bytes(&self) -> Result<u64, ResourceError>;
}

/// Reads `MemAvailable` from `/proc/meminfo`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemMemory;

impl MemorySource for SystemMemory {
    fn available_bytes(&self) -> Result<u64, ResourceError> {
        let text = fs::read_to_string("/proc/meminfo")
            .map_err(|error| config_error(format!("cannot read /proc/meminfo: {error}")))?;
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("MemAvailable:") else {
                continue;
            };
            let mut fields = rest.split_whitespace();
            let value = fields
                .next()
                .and_then(|field| field.parse::<u64>().ok())
                .ok_or_else(|| config_error("invalid MemAvailable in /proc/meminfo"))?;
            let bytes = match fields.next() {
                Some("kB") => value
                    .checked_mul(1024)
                    .ok_or_else(|| config_error("MemAvailable overflows u64"))?,
                None | Some("B") => value,
                Some(unit) => {
                    return Err(config_error(format!(
                        "unsupported MemAvailable unit in /proc/meminfo: {unit}"
                    )));
                }
            };
            return Ok(bytes);
        }
        Err(config_error("MemAvailable is absent from /proc/meminfo"))
    }
}

/// Shared admission policy. Validation happens in [`ResourcePool::open`] /
/// [`ResourcePool::open_with_memory`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceConfig {
    /// Host available-memory hard floor (`TEST_MIN_MEM_GIB` semantics).
    pub min_mem_bytes: u64,
    /// Maximum concurrently admitted VMs across all worktrees using the directory.
    pub max_jobs: u32,
}

impl ResourceConfig {
    pub fn new(min_mem_bytes: u64, max_jobs: u32) -> Result<Self, ResourceError> {
        let config = Self {
            min_mem_bytes,
            max_jobs,
        };
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), ResourceError> {
        if self.min_mem_bytes == 0 {
            return Err(config_error("min_mem_bytes must be positive"));
        }
        if !(1..=64).contains(&self.max_jobs) {
            return Err(config_error("max_jobs must be an integer from 1 to 64"));
        }
        Ok(())
    }
}

/// Forward-port request for a VM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortRequest {
    /// No host-forward port needed (for example a RISC-V VM).
    Disabled,
    /// Choose the first free port from 5555 and 20000..=65535.
    Auto,
    /// Reserve this exact host-forward port for both TCP and UDP.
    Fixed(u16),
}

/// Scheduling class of a VM lease.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VmMode {
    /// Ordinary VM task. May run concurrently with other ordinary VMs up to limits.
    Normal,
    /// Timing-sensitive experiment. Runs alone across all worktrees and excludes normal VMs.
    TimingExclusive,
}

/// One VM's admission request. Callers hold the returned [`VmLease`] until VM exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmRequest {
    /// Memory reserved for this VM (`MEM` semantics).
    pub memory_bytes: u64,
    pub port: PortRequest,
    pub mode: VmMode,
}

impl VmRequest {
    pub fn normal(memory_bytes: u64, port: PortRequest) -> Self {
        Self {
            memory_bytes,
            port,
            mode: VmMode::Normal,
        }
    }

    pub fn timing_exclusive(memory_bytes: u64, port: PortRequest) -> Self {
        Self {
            memory_bytes,
            port,
            mode: VmMode::TimingExclusive,
        }
    }
}

/// Transient admission failures; the scheduler may retry after active work finishes
/// or host memory rises.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unavailable {
    JobLimit {
        active: usize,
        max_jobs: u32,
    },
    Memory {
        available: u64,
        min_mem: u64,
        reserved: u64,
        requested: u64,
    },
    PortBusy {
        port: u16,
    },
    NoPortAvailable,
    TimingExperimentActive,
    NormalTaskActive,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JobLimit { active, max_jobs } => {
                write!(f, "VM job limit reached: {active}/{max_jobs} active")
            }
            Self::Memory {
                available,
                min_mem,
                reserved,
                requested,
            } => write!(
                f,
                "insufficient VM memory headroom: available={available}, min={min_mem}, \
                 reserved={reserved}, requested={requested}"
            ),
            Self::PortBusy { port } => write!(f, "forward port {port} is unavailable for TCP+UDP"),
            Self::NoPortAvailable => write!(f, "no available LoongArch forward port"),
            Self::TimingExperimentActive => {
                write!(f, "a timing experiment holds exclusive VM admission")
            }
            Self::NormalTaskActive => {
                write!(
                    f,
                    "normal VM tasks are active; timing experiment needs exclusivity"
                )
            }
        }
    }
}

/// Admission error separating retryable contention from invalid configuration/state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResourceError {
    Unavailable(Unavailable),
    Configuration(String),
}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(reason) => write!(f, "{reason}"),
            Self::Configuration(message) => write!(f, "resource configuration error: {message}"),
        }
    }
}

impl std::error::Error for ResourceError {}

impl From<Unavailable> for ResourceError {
    fn from(value: Unavailable) -> Self {
        Self::Unavailable(value)
    }
}

/// Shared resource coordinator rooted at a caller-provided directory.
pub struct ResourcePool {
    shared_dir: PathBuf,
    vms_dir: PathBuf,
    ports_dir: PathBuf,
    gate_path: PathBuf,
    timing_path: PathBuf,
    config: ResourceConfig,
    memory: Box<dyn MemorySource>,
}

impl ResourcePool {
    /// Open admission files with the host's `/proc/meminfo` memory source.
    pub fn open(
        shared_dir: impl Into<PathBuf>,
        config: ResourceConfig,
    ) -> Result<Self, ResourceError> {
        Self::open_with_memory(shared_dir, config, SystemMemory)
    }

    /// Open admission files with an alternate memory source (used by deterministic tests).
    pub fn open_with_memory(
        shared_dir: impl Into<PathBuf>,
        config: ResourceConfig,
        memory: impl MemorySource + 'static,
    ) -> Result<Self, ResourceError> {
        config.validate()?;
        let shared_dir = shared_dir.into();
        let vms_dir = shared_dir.join("vms");
        let ports_dir = shared_dir.join("ports");
        for directory in [&shared_dir, &vms_dir, &ports_dir] {
            fs::create_dir_all(directory).map_err(|error| {
                path_error("cannot create shared resource directory", directory, error)
            })?;
        }
        for directory in [&shared_dir, &vms_dir, &ports_dir] {
            let metadata = fs::metadata(directory).map_err(|error| {
                path_error("cannot inspect shared resource directory", directory, error)
            })?;
            if !metadata.is_dir() {
                return Err(config_error(format!(
                    "shared resource path is not a directory: {}",
                    directory.display()
                )));
            }
        }
        let gate_path = shared_dir.join("admission.lock");
        let timing_path = shared_dir.join("timing.lock");
        for path in [&gate_path, &timing_path] {
            open_lock_file(path)?;
        }
        Ok(Self {
            shared_dir,
            vms_dir,
            ports_dir,
            gate_path,
            timing_path,
            config,
            memory: Box::new(memory),
        })
    }

    pub fn shared_dir(&self) -> &Path {
        &self.shared_dir
    }

    pub fn config(&self) -> ResourceConfig {
        self.config
    }

    fn try_lock_timing(&self) -> Result<Option<File>, ResourceError> {
        let timing = open_lock_file(&self.timing_path)?;
        if !try_flock_exclusive(&timing)
            .map_err(|error| path_error("cannot lock timing admission", &self.timing_path, error))?
        {
            return Ok(None);
        }
        Ok(Some(timing))
    }

    /// Cheap advisory check for an active timing-exclusive experiment.
    ///
    /// Takes the admission gate only long enough to probe the timing lock, without
    /// reserving memory, a job slot or a port. This never replaces
    /// [`Self::try_acquire_vm`]: a timing experiment can start after this returns,
    /// so callers must still acquire a lease before launch.
    pub fn check_timing_conflict(&self) -> Result<(), ResourceError> {
        let gate = open_lock_file(&self.gate_path)?;
        gate.lock()
            .map_err(|error| path_error("cannot lock admission gate", &self.gate_path, error))?;
        match self.try_lock_timing()? {
            Some(_) => Ok(()),
            None => Err(Unavailable::TimingExperimentActive.into()),
        }
    }

    /// Attempt to admit one VM. Never waits for capacity, job slots, ports or timing
    /// exclusivity; retryable contention is reported as [`ResourceError::Unavailable`].
    ///
    /// The returned lease owns locks for the VM reservation, optional timing exclusivity
    /// and optional port. Dropping it or terminating the process releases them.
    pub fn try_acquire_vm(&self, request: VmRequest) -> Result<VmLease, ResourceError> {
        validate_request(&request)?;

        let gate = open_lock_file(&self.gate_path)?;
        gate.lock()
            .map_err(|error| path_error("cannot lock admission gate", &self.gate_path, error))?;

        let timing = match self.try_lock_timing()? {
            Some(timing) => timing,
            None => return Err(Unavailable::TimingExperimentActive.into()),
        };
        let (active, reserved) = self.scan_active_vms()?;
        if request.mode == VmMode::TimingExclusive && active > 0 {
            return Err(Unavailable::NormalTaskActive.into());
        }

        if active >= self.config.max_jobs as usize {
            return Err(Unavailable::JobLimit {
                active,
                max_jobs: self.config.max_jobs,
            }
            .into());
        }

        let available = self.memory.available_bytes()?;
        let headroom = available.saturating_sub(self.config.min_mem_bytes);
        if reserved.saturating_add(request.memory_bytes) > headroom {
            return Err(Unavailable::Memory {
                available,
                min_mem: self.config.min_mem_bytes,
                reserved,
                requested: request.memory_bytes,
            }
            .into());
        }

        let port_lease = match request.port {
            PortRequest::Disabled => None,
            PortRequest::Fixed(port) => Some(self.acquire_fixed_port(port)?),
            PortRequest::Auto => Some(self.acquire_auto_port()?),
        };

        let vm_marker = self.create_vm_marker(&request)?;
        let timing_lock = (request.mode == VmMode::TimingExclusive).then_some(timing);
        drop(gate);

        Ok(VmLease {
            _vm_marker: vm_marker,
            _timing_lock: timing_lock,
            port_lease,
            memory_bytes: request.memory_bytes,
            mode: request.mode,
        })
    }

    fn scan_active_vms(&self) -> Result<(usize, u64), ResourceError> {
        let entries = fs::read_dir(&self.vms_dir)
            .map_err(|error| path_error("cannot read VM marker directory", &self.vms_dir, error))?;
        let mut active = 0usize;
        let mut reserved = 0u64;
        for entry in entries {
            let entry = entry.map_err(|error| {
                path_error(
                    "cannot read VM marker directory entry",
                    &self.vms_dir,
                    error,
                )
            })?;
            let path = entry.path();
            if !path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("vm-") && name.ends_with(".lock"))
            {
                continue;
            }
            let file = match open_existing_lock_file(&path) {
                Ok(file) => file,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => return Err(path_error("cannot open VM marker", &path, error)),
            };
            if try_flock_exclusive(&file)
                .map_err(|error| path_error("cannot probe VM marker", &path, error))?
            {
                // Unlocked markers are leftovers from exited processes.
                let _ = fs::remove_file(&path);
                continue;
            }
            let content = fs::read_to_string(&path)
                .map_err(|error| path_error("cannot read active VM marker", &path, error))?;
            let memory = parse_memory_bytes(&content).ok_or_else(|| {
                config_error(format!(
                    "invalid active VM reservation marker {}: {content:?}",
                    path.display()
                ))
            })?;
            active += 1;
            reserved = reserved
                .checked_add(memory)
                .ok_or_else(|| config_error("active VM reservations overflow u64"))?;
        }
        Ok((active, reserved))
    }

    fn create_vm_marker(&self, request: &VmRequest) -> Result<File, ResourceError> {
        let pid = std::process::id();
        loop {
            let sequence = NEXT_MARKER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = self
                .vms_dir
                .join(format!("vm-{pid}-{sequence}-{nanos}.lock"));
            match OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    if !try_flock_exclusive(&file).map_err(|error| {
                        path_error("cannot lock VM reservation marker", &path, error)
                    })? {
                        return Err(config_error(format!(
                            "newly created VM marker is unexpectedly locked: {}",
                            path.display()
                        )));
                    }
                    let mode = match request.mode {
                        VmMode::Normal => "normal",
                        VmMode::TimingExclusive => "timing",
                    };
                    let body = format!(
                        "memory_bytes={}\nmode={mode}\npid={pid}\n",
                        request.memory_bytes
                    );
                    write_marker(&file, body.as_bytes())
                        .map_err(|error| path_error("cannot write VM marker", &path, error))?;
                    return Ok(file);
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(path_error("cannot create VM marker", &path, error)),
            }
        }
    }

    fn port_marker_path(&self, port: u16) -> PathBuf {
        self.ports_dir.join(format!("port-{port}.lock"))
    }

    fn acquire_fixed_port(&self, port: u16) -> Result<PortLease, ResourceError> {
        let path = self.port_marker_path(port);
        let file = open_lock_file(&path)?;
        if !try_flock_exclusive(&file)
            .map_err(|error| path_error("cannot probe port lease", &path, error))?
        {
            return Err(Unavailable::PortBusy { port }.into());
        }
        if !probe_tcp_udp(port) {
            return Err(Unavailable::PortBusy { port }.into());
        }
        let body = format!("port={port}\npid={}\n", std::process::id());
        write_marker(&file, body.as_bytes())
            .map_err(|error| path_error("cannot write port lease marker", &path, error))?;
        Ok(PortLease {
            port,
            _marker: file,
        })
    }

    fn acquire_auto_port(&self) -> Result<PortLease, ResourceError> {
        for port in std::iter::once(DEFAULT_LA_FORWARD_PORT)
            .chain(AUTO_LA_FORWARD_PORT_START..=AUTO_LA_FORWARD_PORT_END)
        {
            let path = self.port_marker_path(port);
            let file = open_lock_file(&path)?;
            if !try_flock_exclusive(&file)
                .map_err(|error| path_error("cannot probe port lease", &path, error))?
            {
                continue;
            }
            if !probe_tcp_udp(port) {
                continue;
            }
            let body = format!("port={port}\npid={}\n", std::process::id());
            write_marker(&file, body.as_bytes())
                .map_err(|error| path_error("cannot write port lease marker", &path, error))?;
            return Ok(PortLease {
                port,
                _marker: file,
            });
        }
        Err(Unavailable::NoPortAvailable.into())
    }
}

fn validate_request(request: &VmRequest) -> Result<(), ResourceError> {
    if request.memory_bytes == 0 {
        return Err(config_error("VM memory_bytes must be positive"));
    }
    if let PortRequest::Fixed(0) = request.port {
        return Err(config_error(
            "forward port must be an integer from 1 to 65535",
        ));
    }
    Ok(())
}

fn parse_memory_bytes(content: &str) -> Option<u64> {
    let mut fields = HashMap::new();
    for line in content.lines() {
        let (key, value) = line.split_once('=')?;
        fields.insert(key.trim(), value.trim());
    }
    fields.get("memory_bytes")?.parse().ok()
}

fn write_marker(file: &File, body: &[u8]) -> io::Result<()> {
    file.set_len(0)?;
    let mut file = file;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(body)?;
    file.flush()
}

fn open_lock_file(path: &Path) -> Result<File, ResourceError> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|error| path_error("cannot open resource lock file", path, error))
}

fn open_existing_lock_file(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).write(true).open(path)
}

fn probe_tcp_udp(port: u16) -> bool {
    let Ok(tcp) = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)) else {
        return false;
    };
    let Ok(udp) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)) else {
        return false;
    };
    drop(udp);
    drop(tcp);
    true
}

struct PortLease {
    port: u16,
    _marker: File,
}

/// Admission lease for one VM. Holds the VM memory/job reservation, optional timing
/// exclusivity and optional LA TCP+UDP port lease until dropped or process exit.
pub struct VmLease {
    _vm_marker: File,
    _timing_lock: Option<File>,
    port_lease: Option<PortLease>,
    memory_bytes: u64,
    mode: VmMode,
}

impl fmt::Debug for VmLease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VmLease")
            .field("memory_bytes", &self.memory_bytes)
            .field("mode", &self.mode)
            .field("port", &self.port())
            .finish()
    }
}

impl VmLease {
    pub fn memory_bytes(&self) -> u64 {
        self.memory_bytes
    }

    pub fn mode(&self) -> VmMode {
        self.mode
    }

    /// Leased LoongArch host-forward port, if requested.
    pub fn port(&self) -> Option<u16> {
        self.port_lease.as_ref().map(|lease| lease.port)
    }

    fn lock_fds(&self) -> [c_int; 3] {
        let mut fds = [-1; 3];
        fds[0] = self._vm_marker.as_raw_fd();
        if let Some(lock) = &self._timing_lock {
            fds[1] = lock.as_raw_fd();
        }
        if let Some(port) = &self.port_lease {
            fds[2] = port._marker.as_raw_fd();
        }
        fds
    }

    /// Spawn a VM process that inherits this lease's task, port and timing lock
    /// descriptors. Only those descriptors lose close-on-exec in the child; the
    /// parent's descriptor flags are not changed. The original parent PID and the
    /// inherited descriptor numbers are passed explicitly for `scripts/container.sh`.
    pub fn spawn(
        &self,
        command: &mut std::process::Command,
    ) -> std::io::Result<std::process::Child> {
        let fds = self.lock_fds();
        let env_fds = fds
            .iter()
            .filter(|fd| **fd >= 0)
            .map(|fd| fd.to_string())
            .collect::<Vec<_>>()
            .join(",");
        command.env(XTEST_CONTAINER_PARENT_PID, std::process::id().to_string());
        command.env(XTEST_CONTAINER_LEASE_FDS, env_fds);
        unsafe {
            command.pre_exec(move || {
                for fd in fds {
                    if fd >= 0 {
                        set_cloexec(fd, false)?;
                    }
                }
                Ok(())
            });
        }
        command.spawn()
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader},
        path::PathBuf,
        process::{Child, ChildStdin, ChildStdout, Command, Stdio},
        sync::{Arc, atomic::AtomicU64},
    };

    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn vm_memory_uses_binary_units_and_rejects_invalid_reservations() {
        for text in ["1G", "1024MiB", "1.0gb", "1073741824"] {
            assert_eq!(memory_bytes(text).unwrap(), GIB);
        }
        for text in ["", "0G", "-1G", "inf", "1Q", "17E"] {
            assert!(memory_bytes(text).is_err(), "{text}");
        }
    }

    struct FixedMemory(u64);

    impl MemorySource for FixedMemory {
        fn available_bytes(&self) -> Result<u64, ResourceError> {
            Ok(self.0)
        }
    }

    struct SharedMemory(Arc<AtomicU64>);

    impl MemorySource for SharedMemory {
        fn available_bytes(&self) -> Result<u64, ResourceError> {
            Ok(self.0.load(Ordering::SeqCst))
        }
    }

    fn make_pool(dir: &Path, min: u64, jobs: u32, available: u64) -> ResourcePool {
        ResourcePool::open_with_memory(
            dir,
            ResourceConfig {
                min_mem_bytes: min,
                max_jobs: jobs,
            },
            FixedMemory(available),
        )
        .unwrap()
    }

    fn unavailable(error: ResourceError) -> Unavailable {
        match error {
            ResourceError::Unavailable(reason) => reason,
            ResourceError::Configuration(message) => panic!("unexpected config error: {message}"),
        }
    }

    fn free_tcp_port() -> u16 {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
        listener.local_addr().unwrap().port()
    }

    #[test]
    fn memory_floor_and_jobs_cap_match_test_shards_semantics() {
        let dir = tempfile::tempdir().unwrap();
        let memory = Arc::new(AtomicU64::new(8 * GIB));
        let config = ResourceConfig::new(2 * GIB, 8).unwrap();
        let admission =
            ResourcePool::open_with_memory(dir.path(), config, SharedMemory(Arc::clone(&memory)))
                .unwrap();

        let request = VmRequest::normal(GIB, PortRequest::Disabled);
        // test_shards.memory_admission_limit(8 GiB, 2 GiB, 1 GiB, 8) == 6.
        let mut leases = Vec::new();
        for _ in 0..6 {
            leases.push(admission.try_acquire_vm(request.clone()).unwrap());
        }
        assert_eq!(
            unavailable(admission.try_acquire_vm(request.clone()).unwrap_err()),
            Unavailable::Memory {
                available: 8 * GIB,
                min_mem: 2 * GIB,
                reserved: 6 * GIB,
                requested: GIB,
            }
        );

        // Memory recovery admits another VM after a lease releases.
        drop(leases.pop());
        memory.store(9 * GIB, Ordering::SeqCst);
        let recovered = admission.try_acquire_vm(request.clone()).unwrap();
        assert_eq!(recovered.memory_bytes(), GIB);
        drop(leases);
        drop(recovered);

        // 5 GiB available and 2 GiB floor leave 3 GiB -> 3 VMs.
        memory.store(5 * GIB, Ordering::SeqCst);
        let mut leases = (0..3)
            .map(|_| admission.try_acquire_vm(request.clone()).unwrap())
            .collect::<Vec<_>>();
        assert!(matches!(
            unavailable(admission.try_acquire_vm(request.clone()).unwrap_err()),
            Unavailable::Memory { .. }
        ));
        drop(leases.drain(..));

        // Below the floor plus one reserve, no VM is admitted.
        memory.store(2 * GIB + GIB / 2, Ordering::SeqCst);
        assert!(matches!(
            unavailable(admission.try_acquire_vm(request.clone()).unwrap_err()),
            Unavailable::Memory {
                available,
                min_mem,
                reserved: 0,
                requested
            } if available == 2 * GIB + GIB / 2 && min_mem == 2 * GIB && requested == GIB
        ));

        // 16 GiB available with jobs=4 caps active VMs at 4.
        let jobs_dir = tempfile::tempdir().unwrap();
        let jobs_pool = make_pool(jobs_dir.path(), 2 * GIB, 4, 16 * GIB);
        let leases = (0..4)
            .map(|_| jobs_pool.try_acquire_vm(request.clone()).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            unavailable(jobs_pool.try_acquire_vm(request.clone()).unwrap_err()),
            Unavailable::JobLimit {
                active: 4,
                max_jobs: 4,
            }
        );
        drop(leases);
        jobs_pool.try_acquire_vm(request).unwrap();
    }

    #[test]
    fn configuration_errors_are_distinct_from_unavailability() {
        let dir = tempfile::tempdir().unwrap();
        for (min, jobs) in [(0, 1), (1, 0), (1, 65)] {
            let error = ResourcePool::open_with_memory(
                dir.path(),
                ResourceConfig {
                    min_mem_bytes: min,
                    max_jobs: jobs,
                },
                FixedMemory(8 * GIB),
            )
            .err()
            .unwrap();
            assert!(
                matches!(error, ResourceError::Configuration(_)),
                "unexpected error: {error}"
            );
        }
        assert!(matches!(
            ResourceConfig::new(0, 8),
            Err(ResourceError::Configuration(_))
        ));

        let file_path = dir.path().join("not-a-directory");
        fs::write(&file_path, b"x").unwrap();
        let error = ResourcePool::open_with_memory(
            &file_path,
            ResourceConfig::new(2 * GIB, 8).unwrap(),
            FixedMemory(8 * GIB),
        )
        .err()
        .unwrap();
        assert!(matches!(error, ResourceError::Configuration(_)));

        let shared = dir.path().join("shared");
        let admission = make_pool(&shared, 2 * GIB, 2, 8 * GIB);
        for request in [
            VmRequest::normal(0, PortRequest::Disabled),
            VmRequest::normal(GIB, PortRequest::Fixed(0)),
        ] {
            let error = admission.try_acquire_vm(request).err().unwrap();
            assert!(
                matches!(error, ResourceError::Configuration(_)),
                "unexpected error: {error}"
            );
        }
    }

    #[test]
    fn timing_experiment_and_normal_vms_exclude_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let pool = make_pool(dir.path(), 2 * GIB, 4, 16 * GIB);
        let normal = VmRequest::normal(GIB, PortRequest::Disabled);
        let timing = VmRequest::timing_exclusive(GIB, PortRequest::Disabled);

        let normal_lease = pool.try_acquire_vm(normal.clone()).unwrap();
        assert_eq!(
            unavailable(pool.try_acquire_vm(timing.clone()).unwrap_err()),
            Unavailable::NormalTaskActive
        );
        let second_normal = pool.try_acquire_vm(normal.clone()).unwrap();
        assert_eq!(second_normal.mode(), VmMode::Normal);
        drop(second_normal);
        drop(normal_lease);

        let timing_lease = pool.try_acquire_vm(timing.clone()).unwrap();
        assert_eq!(timing_lease.mode(), VmMode::TimingExclusive);
        assert_eq!(
            unavailable(pool.try_acquire_vm(timing.clone()).unwrap_err()),
            Unavailable::TimingExperimentActive
        );
        assert_eq!(
            unavailable(pool.try_acquire_vm(normal.clone()).unwrap_err()),
            Unavailable::TimingExperimentActive
        );
        drop(timing_lease);

        pool.try_acquire_vm(normal).unwrap();
    }

    #[test]
    fn timing_conflict_check_is_advisory_and_does_not_reserve_resources() {
        let dir = tempfile::tempdir().unwrap();
        let pool = make_pool(dir.path(), 2 * GIB, 1, 4 * GIB);
        let normal = VmRequest::normal(GIB, PortRequest::Disabled);
        let timing = VmRequest::timing_exclusive(GIB, PortRequest::Disabled);

        // A normal lease does not count as timing-exclusive contention.
        let normal_lease = pool.try_acquire_vm(normal.clone()).unwrap();
        pool.check_timing_conflict().unwrap();
        drop(normal_lease);

        let timing_lease = pool.try_acquire_vm(timing.clone()).unwrap();
        assert_eq!(
            unavailable(pool.check_timing_conflict().unwrap_err()),
            Unavailable::TimingExperimentActive
        );
        // The check neither consumes nor releases the active experiment's locks.
        assert_eq!(
            unavailable(pool.try_acquire_vm(normal.clone()).unwrap_err()),
            Unavailable::TimingExperimentActive
        );
        assert_eq!(
            unavailable(pool.try_acquire_vm(timing.clone()).unwrap_err()),
            Unavailable::TimingExperimentActive
        );
        drop(timing_lease);
        pool.check_timing_conflict().unwrap();
        pool.try_acquire_vm(normal).unwrap();
        pool.check_timing_conflict().unwrap();
    }

    #[test]
    fn la_port_leases_require_free_tcp_and_udp_and_can_be_fixed_or_auto() {
        let dir = tempfile::tempdir().unwrap();
        let pool = make_pool(dir.path(), 2 * GIB, 8, 16 * GIB);
        let memory = GIB;

        // A TCP listener blocks a fixed lease.
        let tcp = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
        let tcp_port = tcp.local_addr().unwrap().port();
        assert_eq!(
            unavailable(
                pool.try_acquire_vm(VmRequest::normal(memory, PortRequest::Fixed(tcp_port)))
                    .unwrap_err()
            ),
            Unavailable::PortBusy { port: tcp_port }
        );

        // A UDP socket also blocks the same port even when TCP is free.
        let udp_port = free_tcp_port();
        let udp = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, udp_port)).unwrap();
        assert_eq!(
            unavailable(
                pool.try_acquire_vm(VmRequest::normal(memory, PortRequest::Fixed(udp_port)))
                    .unwrap_err()
            ),
            Unavailable::PortBusy { port: udp_port }
        );
        drop(tcp);
        drop(udp);

        // Auto leases are unique and block a subsequent fixed lease of the same port.
        let first = pool
            .try_acquire_vm(VmRequest::normal(memory, PortRequest::Auto))
            .unwrap();
        let first_port = first.port().expect("auto lease must return a port");
        let second = pool
            .try_acquire_vm(VmRequest::normal(memory, PortRequest::Auto))
            .unwrap();
        let second_port = second.port().expect("auto lease must return a port");
        assert_ne!(first_port, second_port);
        assert_eq!(
            unavailable(
                pool.try_acquire_vm(VmRequest::normal(memory, PortRequest::Fixed(first_port)))
                    .unwrap_err()
            ),
            Unavailable::PortBusy { port: first_port }
        );
        drop(first);
        let reacquired = pool
            .try_acquire_vm(VmRequest::normal(memory, PortRequest::Fixed(first_port)))
            .unwrap();
        assert_eq!(reacquired.port(), Some(first_port));
        drop(second);

        // Leased ports are bindable for both protocols while the lease is held.
        let tcp_probe = TcpListener::bind((Ipv4Addr::UNSPECIFIED, first_port)).unwrap();
        let udp_probe = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, first_port)).unwrap();
        assert_eq!(tcp_probe.local_addr().unwrap().port(), first_port);
        assert_eq!(udp_probe.local_addr().unwrap().port(), first_port);
        drop(tcp_probe);
        drop(udp_probe);
        assert_eq!(
            pool.try_acquire_vm(VmRequest::normal(memory, PortRequest::Disabled))
                .unwrap()
                .port(),
            None
        );
    }

    #[cfg(test)]
    fn child_exe() -> PathBuf {
        std::env::current_exe().unwrap()
    }

    struct ChildProcess {
        child: Child,
        stdin: Option<ChildStdin>,
        stdout: BufReader<ChildStdout>,
    }

    impl ChildProcess {
        fn spawn(
            dir: &Path,
            kind: &str,
            mode: &str,
            port: &str,
            jobs: u32,
            available: u64,
        ) -> Self {
            let mut command = Command::new(child_exe());
            command
                .arg("--exact")
                .arg("resources::tests::child_lease_helper")
                .arg("--nocapture")
                .env("XTEST_RESOURCE_CHILD_DIR", dir)
                .env("XTEST_RESOURCE_CHILD_KIND", kind)
                .env("XTEST_RESOURCE_CHILD_MODE", mode)
                .env("XTEST_RESOURCE_CHILD_PORT", port)
                .env("XTEST_RESOURCE_CHILD_JOBS", jobs.to_string())
                .env("XTEST_RESOURCE_CHILD_MIN", (2 * GIB).to_string())
                .env("XTEST_RESOURCE_CHILD_AVAILABLE", available.to_string())
                .env("XTEST_RESOURCE_CHILD_MEMORY", GIB.to_string())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit());
            let mut child = command.spawn().unwrap();
            let stdin = child.stdin.take();
            let stdout = BufReader::new(child.stdout.take().unwrap());
            Self {
                child,
                stdin,
                stdout,
            }
        }

        fn wait_for_prefix(&mut self, prefix: &str) -> String {
            let mut seen = String::new();
            loop {
                let mut line = String::new();
                let read = self.stdout.read_line(&mut line).unwrap();
                if read == 0 {
                    panic!(
                        "child exited before {prefix:?}; saw output: {seen:?}; status: {:?}",
                        self.child.try_wait()
                    );
                }
                seen.push_str(&line);
                if let Some(rest) = line.strip_prefix(prefix) {
                    return rest.trim().to_string();
                }
            }
        }

        fn send(&mut self, message: &str) {
            let stdin = self.stdin.as_mut().expect("child stdin is still open");
            stdin.write_all(message.as_bytes()).unwrap();
            stdin.flush().unwrap();
        }

        fn kill_and_wait(&mut self) {
            self.stdin.take();
            let _ = self.child.kill();
            let _ = self.child.wait();
        }

        fn wait_success(&mut self) {
            let status = self.child.wait().unwrap();
            assert!(status.success(), "child failed: {status}");
        }
    }

    impl Drop for ChildProcess {
        fn drop(&mut self) {
            self.kill_and_wait();
        }
    }

    #[test]
    fn child_lease_helper() {
        let Ok(dir) = std::env::var("XTEST_RESOURCE_CHILD_DIR") else {
            return;
        };
        let kind = std::env::var("XTEST_RESOURCE_CHILD_KIND").unwrap();
        let mode = match std::env::var("XTEST_RESOURCE_CHILD_MODE").unwrap().as_str() {
            "normal" => VmMode::Normal,
            "timing" => VmMode::TimingExclusive,
            other => panic!("unknown child mode: {other}"),
        };
        let port = match std::env::var("XTEST_RESOURCE_CHILD_PORT").unwrap().as_str() {
            "disabled" => PortRequest::Disabled,
            "auto" => PortRequest::Auto,
            value => PortRequest::Fixed(value.parse().unwrap()),
        };
        let jobs: u32 = std::env::var("XTEST_RESOURCE_CHILD_JOBS")
            .unwrap()
            .parse()
            .unwrap();
        let min: u64 = std::env::var("XTEST_RESOURCE_CHILD_MIN")
            .unwrap()
            .parse()
            .unwrap();
        let available: u64 = std::env::var("XTEST_RESOURCE_CHILD_AVAILABLE")
            .unwrap()
            .parse()
            .unwrap();
        let memory: u64 = std::env::var("XTEST_RESOURCE_CHILD_MEMORY")
            .unwrap()
            .parse()
            .unwrap();
        let pool = ResourcePool::open_with_memory(
            PathBuf::from(dir),
            ResourceConfig {
                min_mem_bytes: min,
                max_jobs: jobs,
            },
            FixedMemory(available),
        )
        .unwrap();
        let request = VmRequest {
            memory_bytes: memory,
            port,
            mode,
        };
        if kind == "contend" {
            println!("READY");
            io::stdout().flush().unwrap();
            let mut line = String::new();
            io::stdin().read_line(&mut line).unwrap();
            match pool.try_acquire_vm(request) {
                Ok(lease) => {
                    println!("ACQUIRED {}", lease.port().unwrap_or(0));
                    io::stdout().flush().unwrap();
                    line.clear();
                    io::stdin().read_line(&mut line).unwrap();
                    drop(lease);
                    println!("RELEASED");
                    io::stdout().flush().unwrap();
                }
                Err(ResourceError::Unavailable(reason)) => {
                    println!("BUSY {reason}");
                    io::stdout().flush().unwrap();
                }
                Err(error) => panic!("unexpected child error: {error}"),
            }
        } else {
            let lease = pool.try_acquire_vm(request).expect("child acquire failed");
            let port = lease
                .port()
                .map_or_else(|| "none".to_owned(), |port| port.to_string());
            println!("READY {port}");
            io::stdout().flush().unwrap();
            let mut line = String::new();
            let _ = io::stdin().read_line(&mut line);
            drop(lease);
            println!("DONE");
            io::stdout().flush().unwrap();
        }
    }

    #[test]
    fn cross_process_abnormal_exit_releases_vm_reservation_port_and_timing_locks() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("shared");
        let pool = make_pool(&shared, 2 * GIB, 2, 4 * GIB);
        let port = free_tcp_port();

        // A child normally holds memory (leaving one of two slots), the fixed port and a
        // VM marker. Port conflict and reservation competition are visible to the parent.
        let mut child =
            ChildProcess::spawn(&shared, "hold", "normal", &port.to_string(), 2, 4 * GIB);
        assert_eq!(child.wait_for_prefix("READY "), port.to_string());

        let conflict = pool
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Fixed(port)))
            .unwrap_err();
        assert_eq!(unavailable(conflict), Unavailable::PortBusy { port });

        let second = pool
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Auto))
            .unwrap();
        let second_port = second.port().unwrap();
        assert_eq!(
            unavailable(
                pool.try_acquire_vm(VmRequest::normal(GIB, PortRequest::Disabled))
                    .unwrap_err()
            ),
            Unavailable::JobLimit {
                active: 2,
                max_jobs: 2,
            }
        );
        assert_eq!(
            unavailable(
                pool.try_acquire_vm(VmRequest::timing_exclusive(GIB, PortRequest::Disabled))
                    .unwrap_err()
            ),
            Unavailable::NormalTaskActive
        );
        drop(second);

        // SIGKILL releases every flock without cleanup. The stale marker does not count.
        child.kill_and_wait();
        let after_kill = pool
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Fixed(port)))
            .unwrap();
        assert_eq!(after_kill.port(), Some(port));
        let auto_after_kill = pool
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Auto))
            .unwrap();
        assert_ne!(auto_after_kill.port(), Some(port));
        assert_ne!(second_port, port);
        drop(after_kill);
        drop(auto_after_kill);

        // Timing exclusivity is also an flock and must be released on abnormal exit.
        let mut timing_child =
            ChildProcess::spawn(&shared, "hold", "timing", "disabled", 2, 4 * GIB);
        assert_eq!(timing_child.wait_for_prefix("READY "), "none");
        assert_eq!(
            unavailable(
                pool.try_acquire_vm(VmRequest::normal(GIB, PortRequest::Disabled))
                    .unwrap_err()
            ),
            Unavailable::TimingExperimentActive
        );
        timing_child.kill_and_wait();

        let normal = pool
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Disabled))
            .unwrap();
        drop(normal);
        pool.try_acquire_vm(VmRequest::timing_exclusive(GIB, PortRequest::Disabled))
            .unwrap();
    }

    #[test]
    fn child_inspect_helper() {
        if std::env::var_os("XTEST_RESOURCE_CHILD_INSPECT").is_none() {
            return;
        }
        println!(
            "INSPECT_PARENT {}",
            std::env::var("XTEST_CONTAINER_PARENT_PID").unwrap_or_default()
        );
        println!(
            "INSPECT_FDS {}",
            std::env::var("XTEST_CONTAINER_LEASE_FDS").unwrap_or_default()
        );
        let mut targets = fs::read_dir("/proc/self/fd")
            .unwrap()
            .filter_map(Result::ok)
            .filter_map(|entry| fs::read_link(entry.path()).ok())
            .collect::<Vec<_>>();
        targets.sort();
        for target in targets {
            println!("INSPECT_FD {}", target.display());
        }
    }

    #[test]
    fn spawn_inherits_only_this_leases_lock_descriptors() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("shared");
        let pool = make_pool(&shared, 2 * GIB, 4, 16 * GIB);
        let port = free_tcp_port();
        let lease = pool
            .try_acquire_vm(VmRequest::timing_exclusive(GIB, PortRequest::Fixed(port)))
            .unwrap();
        let other_dir = dir.path().join("other");
        let other_pool = make_pool(&other_dir, 2 * GIB, 4, 16 * GIB);
        let other = other_pool
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Disabled))
            .unwrap();
        let fds = lease.lock_fds();
        assert!(fds.iter().all(|fd| *fd >= 0));
        let targets = fds
            .iter()
            .map(|fd| fs::read_link(format!("/proc/self/fd/{fd}")).unwrap())
            .collect::<Vec<_>>();
        let other_fd = other.lock_fds()[0];
        let other_target = fs::read_link(format!("/proc/self/fd/{other_fd}")).unwrap();
        for fd in fds {
            assert_ne!(unsafe { fcntl(fd, F_GETFD) } & FD_CLOEXEC, 0);
        }
        assert_ne!(unsafe { fcntl(other_fd, F_GETFD) } & FD_CLOEXEC, 0);

        let mut command = Command::new(child_exe());
        command
            .args([
                "--exact",
                "resources::tests::child_inspect_helper",
                "--nocapture",
            ])
            .env("XTEST_RESOURCE_CHILD_INSPECT", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let child = lease.spawn(&mut command).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8(output.stdout).unwrap();
        let mut seen_targets = Vec::new();
        let mut parent_env = None;
        let mut fds_env = None;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("INSPECT_FD ") {
                seen_targets.push(PathBuf::from(rest));
            } else if let Some(rest) = line.strip_prefix("INSPECT_PARENT ") {
                parent_env = Some(rest.to_owned());
            } else if let Some(rest) = line.strip_prefix("INSPECT_FDS ") {
                fds_env = Some(rest.to_owned());
            }
        }
        for target in &targets {
            assert!(
                seen_targets.contains(target),
                "missing inherited descriptor {target:?} in {seen_targets:?}"
            );
        }
        assert!(
            !seen_targets.contains(&other_target),
            "unrelated lease descriptor {other_target:?} was inherited: {seen_targets:?}"
        );
        let expected_parent = std::process::id().to_string();
        assert_eq!(parent_env.as_deref(), Some(expected_parent.as_str()));
        let expected_fds = fds
            .iter()
            .map(|fd| fd.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(fds_env.as_deref(), Some(expected_fds.as_str()));
        for fd in fds {
            assert_ne!(unsafe { fcntl(fd, F_GETFD) } & FD_CLOEXEC, 0);
        }
        assert_ne!(unsafe { fcntl(other_fd, F_GETFD) } & FD_CLOEXEC, 0);
    }

    #[test]
    fn concurrent_child_processes_admit_exactly_one_vm() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("shared");
        let mut children = (0..4)
            .map(|_| ChildProcess::spawn(&shared, "contend", "normal", "auto", 4, 3 * GIB))
            .collect::<Vec<_>>();
        for child in &mut children {
            assert_eq!(child.wait_for_prefix("READY"), "");
        }
        for child in &mut children {
            child.send("GO\n");
        }
        let mut acquired = Vec::new();
        let mut busy = Vec::new();
        for (index, child) in children.iter_mut().enumerate() {
            let mut seen = String::new();
            loop {
                let mut line = String::new();
                let read = child.stdout.read_line(&mut line).unwrap();
                assert_ne!(
                    read, 0,
                    "child {index} exited without outcome; saw {seen:?}"
                );
                seen.push_str(&line);
                if let Some(rest) = line.strip_prefix("ACQUIRED ") {
                    acquired.push((index, rest.trim().parse::<u16>().unwrap()));
                    break;
                }
                if let Some(rest) = line.strip_prefix("BUSY ") {
                    busy.push(rest.trim().to_owned());
                    break;
                }
            }
        }
        assert_eq!(
            acquired.len(),
            1,
            "outcomes: acquired={acquired:?} busy={busy:?}"
        );
        assert_eq!(
            busy.len(),
            3,
            "outcomes: acquired={acquired:?} busy={busy:?}"
        );
        for reason in &busy {
            assert!(
                reason.contains("insufficient VM memory headroom"),
                "unexpected busy reason: {reason}"
            );
        }
        let (holder_index, port) = acquired[0];
        assert_ne!(port, 0);
        // The port lease is still held by the child while it waits for RELEASE.
        let fixed = make_pool(&shared, 2 * GIB, 4, 5 * GIB)
            .try_acquire_vm(VmRequest::normal(GIB, PortRequest::Fixed(port)));
        assert!(matches!(
            fixed.unwrap_err(),
            ResourceError::Unavailable(Unavailable::PortBusy { port: busy_port }) if busy_port == port
        ));
        children[holder_index].send("RELEASE\n");
        children[holder_index].wait_for_prefix("RELEASED");
        children[holder_index].wait_success();
    }
}
