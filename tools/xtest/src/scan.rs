use std::{
    collections::{BTreeMap, VecDeque},
    env,
    fs::{self, File},
    io::Write,
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::{Child, Command, ExitCode, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::{
    campaign::publish,
    lifecycle::{self, signals},
    resources::{self, MemorySource, PortRequest, ResourceError, SystemMemory, VmLease, VmRequest},
    shard_plan::{self, ImageListing, Shard},
};

static NEXT_READY_MARKER: AtomicU64 = AtomicU64::new(0);

const READY_WRAPPER: &str = r#"printf 'ready\n' > "$1" || exit 1
shift
exec bash "$@"
"#;

fn add_ready_wrapper(cmd: &mut Command, container_ready: &Path, args: &[&str]) {
    cmd.args(["bash", "-c", READY_WRAPPER, "sh"])
        .arg(container_ready)
        .args(args);
}

pub(crate) struct Scan {
    pub arches: &'static [&'static str],
    pub selectors: Vec<String>,
    pub resume: Option<PathBuf>,
    pub inputs: Vec<PathBuf>,
    pub base: PathBuf,
    pub jobs: usize,
    pub batch_size: usize,
    pub memory: String,
    pub smp: String,
    pub cpu: Option<usize>,
    pub snapshot: String,
    pub script_timeout: Duration,
    pub ltp_timeout: Duration,
}

impl Scan {
    fn require_public_disk_snapshot(&self) -> Result<()> {
        ensure!(
            self.snapshot == "y",
            "scan/resume require SNAPSHOT=y because the public test image may be shared; got: {}",
            self.snapshot
        );
        Ok(())
    }

    fn container(&self, out: &Path) -> Command {
        let mut cmd = Command::new("bash");
        cmd.env("CONTAINER_TEST_RESULTS_DIR", out)
            .args(["scripts/container.sh", "env"])
            .arg(format!("SNAPSHOT={}", self.snapshot))
            .arg(format!("MEM={}", self.memory))
            .arg(format!("SMP={}", self.smp));
        if let Some(cpu) = self.cpu {
            cmd.args(["taskset", "-c"]).arg(cpu.to_string()).arg("env");
        }
        cmd
    }

    fn operation(&self, out: &Path, operation: &str) -> Command {
        let mut cmd = self.container(out);
        cmd.args(["python3", "-B", "scripts/test-shards.py", operation]);
        if operation != "--finish" {
            cmd.args(self.arches);
        }
        cmd
    }

    fn discover(&self, out: &Path) -> Result<BTreeMap<String, Vec<Shard>>> {
        let output = self.operation(out, "--listing").output()?;
        ensure!(
            output.status.success(),
            "image listing failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut listings: BTreeMap<String, BTreeMap<String, Vec<String>>> =
            serde_json::from_slice(&output.stdout)?;
        let mut discovered = BTreeMap::new();
        for &arch in self.arches {
            let listing = ImageListing {
                image: format!("testdata/sdcard-{arch}.img").into(),
                files: listings.remove(arch).context("missing image listing")?,
            };
            discovered.insert(
                arch.into(),
                shard_plan::discover_shards(arch, &listing, self.batch_size)?,
            );
        }
        Ok(discovered)
    }

    fn resume_file(&self) -> Result<Option<PathBuf>> {
        self.resume
            .as_ref()
            .map(|csv| {
                let path = csv.canonicalize()?;
                ensure!(
                    path.is_file() && path.starts_with(self.base.canonicalize()?),
                    "expected results file under {}",
                    self.base.display()
                );
                Ok(path)
            })
            .transpose()
    }

    fn launch(
        &self,
        out: &Path,
        manifest: &Value,
        shard: &Shard,
        lease: &VmLease,
        ready: &Path,
    ) -> Result<Child> {
        self.require_public_disk_snapshot()?;
        ensure!(
            shard
                .log
                .file_name()
                .is_some_and(|name| name == shard.log.as_os_str()),
            "invalid shard log"
        );
        let log = File::create_new(out.join(&shard.log))?;
        let mut cmd = self.container(out);
        cmd.arg(format!("TEST_SHARD={}", shard.selector));
        if let Some(port) = lease.port() {
            cmd.arg(format!("HOSTFWD_PORT={port}"));
        }
        let elf = manifest["builds"][&shard.arch]["elf"]
            .as_str()
            .context("missing kernel path")?;
        let ready_name = ready.file_name().context("invalid readiness marker path")?;
        let container_ready = Path::new("/test-results").join(ready_name);
        let disk = format!("/workspace/starryos/testdata/sdcard-{}.img", shard.arch);
        add_ready_wrapper(
            &mut cmd,
            &container_ready,
            &[
                "scripts/run-contest.sh",
                shard.arch.as_str(),
                elf,
                disk.as_str(),
                self.snapshot.as_str(),
            ],
        );
        cmd.stdin(Stdio::null())
            .stderr(log.try_clone()?)
            .stdout(log);
        Ok(lease.spawn(&mut cmd)?)
    }

    pub(crate) fn execute(self, root: &Path) -> Result<ExitCode> {
        self.require_public_disk_snapshot()?;
        signals::reset();
        signals::install();
        let initial = lifecycle::identity(root, &[])?;
        let resume = self.resume_file()?;
        fs::create_dir_all(&self.base)?;
        let id = lifecycle::uuid_hex()?;
        let out = self.base.canonicalize()?.join(format!("shards-{id}"));
        fs::create_dir(&out)?;
        println!("Evidence: {}", out.display());
        let mut manifest = lifecycle::prepare_scan(root, &out, &self.inputs)?;
        let mut resume_plan = None;
        if let Some(csv) = &resume {
            let previous = csv.with_file_name("manifest.json");
            ensure!(
                previous.try_exists()?,
                "resume requires the original manifest with its request plan at {}; legacy results.csv remains history-only",
                previous.display()
            );
            let old: Value = serde_json::from_slice(&fs::read(previous)?)?;
            for key in ["source_tree", "container_id"] {
                ensure!(
                    old[key].is_null() || old[key] == manifest[key],
                    "resume input changed: {key}"
                );
            }
            ensure!(
                old["source_conflict"] != true
                    && !old["artifact_conflicts"]
                        .as_array()
                        .is_some_and(|items| !items.is_empty()),
                "conflicting source or artifact in resume evidence"
            );
            let requests = old
                .get("requests")
                .context("resume manifest missing original request plan")?;
            let requests: Vec<Shard> = serde_json::from_value(requests.clone())
                .context("invalid original request plan in resume manifest")?;
            manifest["resume_from"] = old["run_id"].clone();
            manifest["resume_csv_sha256"] = json!(format!(
                "{:x}",
                sha2::digest::Output::<sha2::Sha256>::from(lifecycle::file_hash(csv)?)
            ));
            resume_plan = Some(requests);
        }
        let discovered = self.discover(&out)?;
        let tasks = if let Some(csv) = &resume {
            crate::shard_resume::select_resume_tasks(
                &discovered.into_values().flatten().collect::<Vec<_>>(),
                &self
                    .arches
                    .iter()
                    .map(|&arch| arch.to_owned())
                    .collect::<Vec<_>>(),
                csv,
                resume_plan
                    .as_deref()
                    .context("missing original request plan for resume")?,
                self.batch_size,
            )?
        } else if self.selectors.is_empty() {
            shard_plan::interleave_shards(&discovered)
        } else {
            shard_plan::select_shards(&discovered, self.arches, &self.selectors, self.batch_size)?
        };
        if tasks.is_empty() {
            ensure!(resume.is_some(), "no shards selected");
            println!("No unfinished shards");
            return Ok(ExitCode::SUCCESS);
        }
        let plan = json!({
            "run_id": id, "mode": "shards", "resumed_from": resume,
            "command": env::args().collect::<Vec<_>>(),
            "jobs": self.jobs, "requests": tasks, "builds": {},
            "batch_size": self.batch_size, "cpu_affinity": self.cpu,
            "script_timeout_seconds": self.script_timeout.as_secs_f64(),
            "ltp_timeout_seconds": self.ltp_timeout.as_secs_f64(),
            "environment": {"MEM": self.memory,"SMP": self.smp,"SNAPSHOT": self.snapshot},
        });
        manifest
            .as_object_mut()
            .unwrap()
            .extend(plan.as_object().unwrap().clone());
        let path = out.join("manifest.json");
        publish(&path, &manifest)?;
        ensure!(
            lifecycle::identity(root, &[])? == initial,
            "source changed before build"
        );
        let image = lifecycle::container_image(root)?;
        ensure!(
            lifecycle::container_id(&image).as_deref() == manifest["container_id"].as_str(),
            "container changed"
        );
        ensure!(signals::received() == 0, "interrupted before build");
        let build = lifecycle::run_supervised(self.operation(&out, "--build"))?;
        if !build.success() {
            return Ok(ExitCode::from(lifecycle::status_code(build) as u8));
        }
        let built: Value = serde_json::from_slice(&fs::read(&path)?)?;
        ensure!(
            built["requests"] == manifest["requests"]
                && built["source_tree"] == manifest["source_tree"]
                && built["source_conflict"] != true
                && lifecycle::identity(root, &[])? == initial,
            "inputs changed during shard build"
        );
        for &arch in self.arches {
            ensure!(
                built["builds"][arch]["elf_sha256"].is_string()
                    && built["builds"][arch]["image_sha256"].is_string(),
                "missing {arch} build fingerprints"
            );
        }
        let result = self.dispatch(&out, &built, tasks);
        let finish = self.operation(&out, "--finish").status()?;
        ensure!(
            lifecycle::identity(root, &[])? == initial,
            "source changed during shard execution"
        );
        if !finish.success() && result.as_ref().is_ok_and(|code| *code == ExitCode::SUCCESS) {
            return Ok(ExitCode::from(2));
        }
        result
    }

    fn dispatch(&self, out: &Path, manifest: &Value, tasks: Vec<Shard>) -> Result<ExitCode> {
        let pool = resources::host_pool()?;
        let reserve = resources::memory_bytes(&self.memory)?;
        let mut queue: VecDeque<_> = tasks.into();
        let mut active: Vec<Active> = Vec::new();
        let mut results = File::create_new(out.join("results.csv"))?;
        let mut samples = File::create_new(out.join("resources.csv"))?;
        writeln!(
            results,
            "arch,selector,status,return_code,duration_s,log,recovery_of,ltp_outcomes,ltp_errors"
        )?;
        writeln!(
            samples,
            "elapsed_s,mem_available_gib,cpu_busy_pct,load1,active"
        )?;
        let start = Instant::now();
        let mut sampled = start;
        let mut cpu = cpu_totals()?;
        let mut minimum = u64::MAX;
        let mut completed = 0;
        let mut failed = false;
        let mut abort = None;
        while !queue.is_empty() || !active.is_empty() {
            let available = SystemMemory.available_bytes()?;
            minimum = minimum.min(available);
            if signals::received() != 0 {
                abort = Some((
                    "interrupted",
                    format!("host signal {}", signals::received()),
                ));
            } else if available < pool.config().min_mem_bytes {
                abort = Some((
                    "resource_guard",
                    format!("MemAvailable below {} bytes", pool.config().min_mem_bytes),
                ));
            }
            if sampled.elapsed() >= Duration::from_secs(1) {
                let current = cpu_totals()?;
                let busy = 100.
                    * (1.
                        - current.1.saturating_sub(cpu.1) as f64
                            / current.0.saturating_sub(cpu.0).max(1) as f64);
                let load = fs::read_to_string("/proc/loadavg")?;
                writeln!(
                    samples,
                    "{:.1},{:.3},{busy:.1},{},{}",
                    start.elapsed().as_secs_f64(),
                    available as f64 / 1073741824.,
                    load.split_whitespace().next().context("missing load")?,
                    active.len()
                )?;
                cpu = current;
                sampled = Instant::now();
            }
            let current = std::mem::take(&mut active);
            for mut done in current {
                let now = Instant::now();
                done.observe_ready(now)?;
                let exited = done.child.try_wait()?.is_some();
                let status = done
                    .timer
                    .status(exited, abort.as_ref().map(|(why, _)| *why), now);
                let Some(status) = status else {
                    active.push(done);
                    continue;
                };
                let stopped = done.stop()?;
                let exit = done.child.wait()?;
                done.remove_ready();
                let code = stopped.map_or_else(
                    || exit.code().unwrap_or(-exit.signal().unwrap_or(0)),
                    |signal| -signal,
                );
                failed |= !record(&mut results, out, &done, status, code, &mut queue)?;
                completed += 1;
            }
            while abort.is_none()
                && signals::received() == 0
                && active.len() < self.jobs
                && let Some(shard) = queue.front()
            {
                let port = if shard.arch == "la" {
                    PortRequest::Auto
                } else {
                    PortRequest::Disabled
                };
                let request = if self.cpu.is_some() {
                    VmRequest::timing_exclusive(reserve, port)
                } else {
                    VmRequest::normal(reserve, port)
                };
                let lease = match pool.try_acquire_vm(request) {
                    Ok(lease) => lease,
                    Err(ResourceError::Unavailable(reason)) => {
                        if active.is_empty() {
                            abort = Some(("resource_admission", reason.to_string()));
                        }
                        break;
                    }
                    Err(error) => return Err(error.into()),
                };
                let shard = queue.pop_front().unwrap();
                let timeout = if shard.selector.starts_with("ltp-batch:") {
                    self.ltp_timeout
                } else {
                    self.script_timeout
                };
                let ready = out.join(format!(
                    ".xtest-ready-{}-{}",
                    std::process::id(),
                    NEXT_READY_MARKER.fetch_add(1, Ordering::Relaxed)
                ));
                let timer = ShardTimer::new(timeout);
                match self.launch(out, manifest, &shard, &lease, &ready) {
                    Ok(child) => active.push(Active {
                        shard,
                        child,
                        _lease: lease,
                        timer,
                        ready,
                    }),
                    Err(error) => {
                        remove_ready_marker(&ready);
                        eprintln!("{}: {error}", shard.selector);
                        csv_line(
                            &mut results,
                            &[
                                &shard.arch,
                                &shard.selector,
                                "launch_error",
                                "",
                                "0",
                                "",
                                &shard.recovery_of,
                                "",
                                "",
                            ],
                        )?;
                        completed += 1;
                        failed = true;
                    }
                }
            }
            if let Some((why, _)) = &abort {
                for task in &queue {
                    csv_line(
                        &mut results,
                        &[
                            &task.arch,
                            &task.selector,
                            &format!("not_run_{why}"),
                            "",
                            "0",
                            "",
                            &task.recovery_of,
                            "",
                            "",
                        ],
                    )?;
                }
                break;
            }
            if !active.is_empty() {
                thread::sleep(Duration::from_millis(100));
            }
        }
        let mut updated = manifest.clone();
        updated["abort_reason"] = json!(abort.as_ref().map(|(_, reason)| reason));
        let tmp = out.join("dispatch.json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(&updated)?)?;
        fs::rename(tmp, out.join("manifest.json"))?;
        let mut summary = File::create_new(out.join("summary.txt"))?;
        writeln!(summary, "architectures={}", self.arches.join(","))?;
        writeln!(summary, "concurrency={}", self.jobs)?;
        writeln!(summary, "memory_admission=adaptive")?;
        writeln!(
            summary,
            "vm_memory_reserve_gib={:.3}",
            reserve as f64 / 1073741824.
        )?;
        writeln!(summary, "ltp_batch_size={}", self.batch_size)?;
        writeln!(
            summary,
            "script_timeout_seconds={}",
            self.script_timeout.as_secs_f64()
        )?;
        writeln!(
            summary,
            "ltp_timeout_seconds={}",
            self.ltp_timeout.as_secs_f64()
        )?;
        writeln!(
            summary,
            "resumed_from={}",
            self.resume
                .as_deref()
                .unwrap_or(Path::new("none"))
                .display()
        )?;
        writeln!(summary, "selected_shards={}", completed + queue.len())?;
        writeln!(summary, "finished_or_stopped={completed}")?;
        writeln!(
            summary,
            "min_mem_available_gib={:.3}",
            minimum as f64 / 1073741824.
        )?;
        writeln!(
            summary,
            "abort_reason={}",
            abort.as_ref().map_or("none", |(_, reason)| reason)
        )?;
        writeln!(summary, "results_csv={}/results.csv", out.display())?;
        writeln!(summary, "resources_csv={}/resources.csv", out.display())?;
        println!("{}", fs::read_to_string(out.join("summary.txt"))?);
        Ok(ExitCode::from(if signals::received() != 0 {
            128 + signals::received() as u8
        } else if abort.is_some() {
            2
        } else {
            u8::from(failed)
        }))
    }
}

struct ShardTimer {
    launched: Instant,
    started: Option<Instant>,
    timeout: Duration,
}

impl ShardTimer {
    fn new(timeout: Duration) -> Self {
        Self {
            launched: Instant::now(),
            started: None,
            timeout,
        }
    }

    fn start_from_ready(&mut self, now: Instant) {
        if self.started.is_none() {
            self.started = Some(now);
        }
    }

    fn status(
        &self,
        exited: bool,
        abort: Option<&'static str>,
        now: Instant,
    ) -> Option<&'static str> {
        if exited {
            Some("finished")
        } else if let Some(reason) = abort {
            Some(reason)
        } else if self.started.is_some_and(|started| {
            now.checked_duration_since(started)
                .is_some_and(|elapsed| elapsed >= self.timeout)
        }) {
            Some("timeout")
        } else {
            None
        }
    }

    fn elapsed(&self, now: Instant) -> Duration {
        now.checked_duration_since(self.started.unwrap_or(self.launched))
            .unwrap_or_default()
    }
}

fn remove_ready_marker(path: &Path) {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => eprintln!(
            "warning: cannot remove readiness marker {}: {error}",
            path.display()
        ),
    }
}

fn observe_ready_marker(ready: &Path, timer: &mut ShardTimer, now: Instant) -> Result<bool> {
    if timer.started.is_some() {
        return Ok(true);
    }
    if !ready.try_exists()? {
        return Ok(false);
    }
    timer.start_from_ready(now);
    remove_ready_marker(ready);
    Ok(true)
}

struct Active {
    shard: Shard,
    child: Child,
    _lease: VmLease,
    timer: ShardTimer,
    ready: PathBuf,
}

impl Active {
    fn observe_ready(&mut self, now: Instant) -> Result<bool> {
        observe_ready_marker(&self.ready, &mut self.timer, now)
    }

    fn remove_ready(&self) {
        remove_ready_marker(&self.ready);
    }

    fn stop(&mut self) -> Result<Option<i32>> {
        if self.child.try_wait()?.is_none() {
            signals::send(self.child.id(), 15);
            let deadline = Instant::now() + Duration::from_secs(10);
            while self.child.try_wait()?.is_none() {
                if Instant::now() >= deadline {
                    self.child.kill()?;
                    self.child.wait()?;
                    return Ok(Some(9));
                }
                thread::sleep(Duration::from_millis(20));
            }
            return Ok(Some(15));
        }
        Ok(None)
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        let _ = self.stop();
        self.remove_ready();
    }
}

fn record(
    file: &mut File,
    out: &Path,
    done: &Active,
    mut status: &str,
    code: i32,
    queue: &mut VecDeque<Shard>,
) -> Result<bool> {
    let task = &done.shard;
    let log = out.join(&task.log);
    let mut outcomes = String::new();
    let mut errors = String::new();
    if let Some((_, cases)) = shard_plan::ltp_selector_parts(&task.selector) {
        let coverage = crate::shard_resume::check_ltp(&cases, Some(&log))?;
        outcomes = serde_json::to_string(&coverage.outcomes)?;
        errors = coverage.errors.join("; ");
        if coverage.conflicts.is_empty() && matches!(status, "finished" | "timeout") {
            let recovered =
                crate::shard_resume::unstarted_ltp_tasks(task, out, Some(&coverage.missing()))?;
            for shard in recovered.into_iter().rev() {
                queue.push_front(shard);
            }
        }
        if status == "finished" && !errors.is_empty() {
            status = "ltp_mismatch";
        }
    }
    csv_line(
        file,
        &[
            &task.arch,
            &task.selector,
            status,
            &code.to_string(),
            &format!("{:.1}", done.timer.elapsed(Instant::now()).as_secs_f64()),
            task.log.to_str().context("invalid log name")?,
            &task.recovery_of,
            &outcomes,
            &errors,
        ],
    )?;
    println!("{}: {status} rc={code}", task.log.display());
    Ok(status == "finished" && code == 0)
}

fn csv_line(file: &mut File, fields: &[&str]) -> Result<()> {
    for (i, field) in fields.iter().enumerate() {
        if i != 0 {
            file.write_all(b",")?;
        }
        if field.contains([',', '"', '\r', '\n']) {
            write!(file, "\"{}\"", field.replace('"', "\"\""))?;
        } else {
            file.write_all(field.as_bytes())?;
        }
    }
    file.write_all(b"\r\n")?;
    Ok(())
}

fn cpu_totals() -> Result<(u64, u64)> {
    let stat = fs::read_to_string("/proc/stat")?;
    let values: Vec<u64> = stat
        .lines()
        .next()
        .context("missing CPU stats")?
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    ensure!(values.len() >= 5, "invalid CPU stats");
    Ok((values.iter().sum(), values[3] + values[4]))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn resume_stays_inside_the_evidence_root() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let base = tmp.path().join("results");
        fs::create_dir(&base)?;
        let csv = base.join("results.csv");
        fs::write(&csv, "")?;
        let mut scan = Scan {
            arches: &["la"],
            selectors: vec![],
            resume: Some(csv.clone()),
            inputs: vec![],
            base,
            jobs: 1,
            batch_size: 32,
            memory: "1G".into(),
            smp: "1".into(),
            cpu: None,
            snapshot: "y".into(),
            script_timeout: Duration::from_secs(10),
            ltp_timeout: Duration::from_secs(10),
        };
        assert_eq!(scan.resume_file()?, Some(csv.canonicalize()?));
        let outside = tmp.path().join("outside.csv");
        fs::write(&outside, "")?;
        symlink(&outside, scan.base.join("link.csv"))?;
        scan.resume = Some(scan.base.join("link.csv"));
        assert!(scan.resume_file().is_err());
        scan.resume = Some(outside);
        assert!(scan.resume_file().is_err());
        Ok(())
    }

    #[test]
    fn public_disk_snapshot_is_rejected_before_any_evidence_is_created() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let base = temp.path().join("results");
        let scan = Scan {
            arches: &["rv"],
            selectors: vec![],
            resume: None,
            inputs: vec![],
            base: base.clone(),
            jobs: 1,
            batch_size: 32,
            memory: "1G".into(),
            smp: "1".into(),
            cpu: None,
            snapshot: "n".into(),
            script_timeout: Duration::from_secs(10),
            ltp_timeout: Duration::from_secs(10),
        };
        let error = scan.execute(temp.path()).unwrap_err();
        assert!(error.to_string().contains("SNAPSHOT=y"), "{error}");
        assert!(!base.exists());
        Ok(())
    }

    #[test]
    fn csv_preserves_duplicate_cases_and_diagnostics() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("results.csv");
        let mut file = File::create_new(&path)?;
        let fields = [
            "rv",
            "ltp-batch:musl:a,a",
            "[0,\"unfinished\"]",
            "quoted \"text\",\nnext",
        ];
        csv_line(&mut file, &fields)?;
        let rows = crate::import::csv_rows(&fs::read_to_string(path)?)?;
        assert_eq!(rows, vec![fields]);
        Ok(())
    }

    #[test]
    fn timeout_starts_at_ready_not_container_launch() {
        let now = Instant::now();
        let launched = now.checked_sub(Duration::from_secs(60)).unwrap();
        let mut timer = ShardTimer {
            launched,
            started: None,
            timeout: Duration::from_secs(5),
        };
        assert_eq!(timer.status(false, None, now), None);
        let ready = now;
        timer.start_from_ready(ready);
        assert_eq!(
            timer.status(false, None, ready + Duration::from_millis(4999)),
            None
        );
        assert_eq!(
            timer.status(false, None, ready + Duration::from_secs(5)),
            Some("timeout")
        );
        assert_eq!(
            timer.status(false, Some("interrupted"), ready + Duration::from_secs(5)),
            Some("interrupted")
        );
        assert_eq!(
            timer.status(true, Some("interrupted"), ready + Duration::from_secs(5)),
            Some("finished")
        );
        timer.start_from_ready(ready + Duration::from_secs(4));
        assert_eq!(
            timer.status(false, None, ready + Duration::from_secs(5)),
            Some("timeout")
        );
        assert_eq!(
            timer.elapsed(ready + Duration::from_secs(3)),
            Duration::from_secs(3)
        );
    }

    #[test]
    fn readiness_marker_starts_once_and_is_removed() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let marker = temp.path().join(".xtest-ready");
        let now = Instant::now();
        let mut timer = ShardTimer {
            launched: now,
            started: None,
            timeout: Duration::from_secs(5),
        };
        assert!(!observe_ready_marker(&marker, &mut timer, now)?);
        fs::write(&marker, "ready\n")?;
        assert!(observe_ready_marker(&marker, &mut timer, now)?);
        assert!(!marker.try_exists()?);
        assert_eq!(timer.started, Some(now));
        assert!(observe_ready_marker(
            &marker,
            &mut timer,
            now + Duration::from_secs(4)
        )?);
        assert_eq!(timer.started, Some(now));
        Ok(())
    }

    #[test]
    fn ready_wrapper_signals_before_run_contest_and_preserves_arguments() -> Result<()> {
        let temp = tempfile::tempdir()?;
        fs::create_dir(temp.path().join("scripts"))?;
        fs::write(
            temp.path().join("scripts/run-contest.sh"),
            r#"#!/usr/bin/env bash
set -euo pipefail
if [[ -f "$TEST_READY_MARKER" ]]; then echo ready; else echo missing; fi
printf 'args=%s\n' "$*"
"#,
        )?;
        let marker = temp.path().join(".xtest-ready");
        let mut cmd = Command::new("env");
        cmd.current_dir(temp.path())
            .env("TEST_READY_MARKER", &marker);
        add_ready_wrapper(
            &mut cmd,
            &marker,
            &[
                "scripts/run-contest.sh",
                "rv",
                "kernel.elf",
                "disk.img",
                "y",
            ],
        );
        let output = cmd.output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout)?,
            "ready\nargs=rv kernel.elf disk.img y\n"
        );
        assert_eq!(fs::read_to_string(&marker)?, "ready\n");
        Ok(())
    }
}
