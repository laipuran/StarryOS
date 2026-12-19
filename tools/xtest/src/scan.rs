use std::{
    collections::{BTreeMap, VecDeque},
    env,
    fs::{self, File},
    io::{self, Write},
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
    lifecycle::{
        self, ChildReaders, Heartbeat, PROCESS_LOG, run_logged, signals, spawn_logged_child,
    },
    output::{self, ExitClass, ExitStatus},
    presentation,
    resources::{self, MemorySource, PortRequest, ResourceError, SystemMemory, VmLease, VmRequest},
    shard_plan::{self, ImageListing, Shard},
};

fn append_process_marker(out: &Path, label: &str) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(out.join(PROCESS_LOG))
        .with_context(|| format!("opening process log in {}", out.display()))?;
    writeln!(file, "== {label} ==")?;
    Ok(())
}

fn log_captured_process(
    out: &Path,
    label: &str,
    stdout: &[u8],
    stderr: &[u8],
    verbose: bool,
) -> Result<()> {
    append_process_marker(out, label)?;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(out.join(PROCESS_LOG))?;
    for bytes in [stdout, stderr] {
        if bytes.is_empty() {
            continue;
        }
        file.write_all(bytes)?;
        if !bytes.ends_with(b"\n") {
            file.write_all(b"\n")?;
        }
    }
    if verbose {
        let mut terminal = io::stderr().lock();
        terminal.write_all(stdout)?;
        terminal.write_all(stderr)?;
        terminal.flush()?;
    }
    Ok(())
}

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

#[derive(Clone)]
struct ScanOutcome {
    mode: &'static str,
    evidence: PathBuf,
    run_id: Option<String>,
    plan_id: Option<String>,
    resumed_from: Option<String>,
    source_results_csv: Option<PathBuf>,
    requests: Vec<Shard>,
    exit: ExitStatus,
    errors: Vec<String>,
    no_unfinished_shards: bool,
}

fn interrupted_status(signal: i32) -> ExitStatus {
    ExitStatus::cancelled(128 + signal as u8)
}

fn dispatch_exit_status(
    signal: i32,
    abort: Option<&'static str>,
    launch_failed: bool,
    shard_failed: bool,
) -> ExitStatus {
    if signal != 0 {
        return interrupted_status(signal);
    }
    if abort == Some("interrupted") {
        return ExitStatus::cancelled(1);
    }
    if abort.is_some() {
        return ExitStatus::infrastructure(2);
    }
    if launch_failed {
        return ExitStatus::infrastructure(1);
    }
    if shard_failed {
        return ExitStatus::new(ExitClass::ShardFailure, 1);
    }
    ExitStatus::SUCCESS
}

fn apply_finish_failure(exit: ExitStatus, failed: bool) -> ExitStatus {
    if !failed {
        return exit;
    }
    let code = if exit.code == 0 { 2 } else { exit.code };
    ExitStatus::new(exit.class.combine(ExitClass::InfrastructureFailure), code)
}

fn shard_request_json(shard: &Shard) -> Value {
    json!({
        "arch": shard.arch,
        "selector": shard.selector,
        "log": shard.log.display().to_string(),
        "recovery_of": shard.recovery_of,
    })
}

fn parse_shard_results(out: &Path, errors: &mut Vec<String>) -> Vec<Value> {
    let path = out.join("results.csv");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            errors.push(format!(
                "cannot read results.csv at {}: {error}",
                path.display()
            ));
            return Vec::new();
        }
    };
    let rows = match crate::import::csv_rows(&text) {
        Ok(rows) => rows,
        Err(error) => {
            errors.push(format!(
                "invalid results.csv at {}: {error}",
                path.display()
            ));
            return Vec::new();
        }
    };
    let mut iter = rows.into_iter();
    let Some(header) = iter.next() else {
        errors.push(format!("empty results.csv: {}", path.display()));
        return Vec::new();
    };
    let mut columns = BTreeMap::<&str, usize>::new();
    for (index, name) in header.iter().enumerate() {
        if columns.insert(name.as_str(), index).is_some() {
            errors.push(format!("duplicate results CSV column: {name}"));
        }
    }
    for name in [
        "arch",
        "selector",
        "status",
        "return_code",
        "log",
        "recovery_of",
        "ltp_outcomes",
        "ltp_errors",
    ] {
        if !columns.contains_key(name) {
            errors.push(format!("results.csv missing column: {name}"));
            return Vec::new();
        }
    }
    let mut shards = Vec::new();
    for (row_index, row) in iter.enumerate() {
        let line = row_index + 2;
        if row.len() != header.len() {
            errors.push(format!("invalid results.csv record {line}"));
            continue;
        }
        let get = |name: &str| -> &str { row[columns[name]].as_str() };
        let arch = get("arch");
        let selector = get("selector");
        let status = get("status");
        let log_field = get("log");
        let ltp_errors = get("ltp_errors").to_owned();
        let mut row_errors = Vec::new();
        let return_text = get("return_code").trim();
        let return_code = if return_text.is_empty() {
            Value::Null
        } else {
            match return_text.parse::<i64>() {
                Ok(code) => json!(code),
                Err(_) => {
                    row_errors.push(format!(
                        "invalid return_code in results.csv record {line}: {return_text}"
                    ));
                    Value::Null
                }
            }
        };
        let outcomes_text = get("ltp_outcomes").trim();
        let ltp_outcomes = if outcomes_text.is_empty() {
            Value::Null
        } else {
            match serde_json::from_str::<Value>(outcomes_text) {
                Ok(value) => {
                    if !value.is_array() {
                        row_errors.push(format!(
                            "ltp_outcomes in results.csv record {line} is not an array"
                        ));
                    }
                    value
                }
                Err(error) => {
                    row_errors.push(format!(
                        "invalid ltp_outcomes in results.csv record {line}: {error}"
                    ));
                    Value::Null
                }
            }
        };
        if !ltp_errors.is_empty() {
            row_errors.push(ltp_errors.clone());
        }
        let log_path = if log_field.is_empty() {
            None
        } else {
            let relative = Path::new(log_field);
            let single = relative.is_relative()
                && relative.components().count() == 1
                && relative
                    .components()
                    .all(|component| matches!(component, std::path::Component::Normal(_)));
            if !single {
                row_errors.push(format!(
                    "unsafe shard log path in results.csv record {line}: {log_field}"
                ));
                None
            } else {
                Some(out.join(relative))
            }
        };
        if let Some(log_path) = &log_path
            && !status.starts_with("not_run")
            && status != "launch_error"
            && !log_path.is_file()
        {
            row_errors.push(format!("missing shard log: {}", log_path.display()));
        }
        if status == "launch_error" {
            row_errors.push("shard launch failed".to_owned());
        } else if status.starts_with("not_run_") {
            row_errors.push(format!("shard not run: {status}"));
        } else if status == "timeout" {
            row_errors.push("shard timed out".to_owned());
        } else if status == "ltp_mismatch" {
            if ltp_errors.is_empty() {
                row_errors.push("LTP coverage mismatch".to_owned());
            }
        } else if status == "finished" {
            if let Some(code) = return_code.as_i64()
                && code != 0
            {
                row_errors.push(format!("shard exited with code {code}"));
            }
        } else {
            row_errors.push(format!("shard status: {status}"));
        }
        let duration_s = columns
            .get("duration_s")
            .map(|&index| row[index].trim().parse::<f64>().ok())
            .unwrap_or(None);
        shards.push(json!({
            "arch": arch,
            "selector": selector,
            "status": status,
            "return_code": return_code,
            "duration_s": duration_s,
            "log": log_field,
            "log_path": log_path.as_ref().map(|path| path.display().to_string()),
            "recovery_of": get("recovery_of"),
            "ltp_outcomes": ltp_outcomes,
            "ltp_errors": ltp_errors,
            "errors": row_errors,
        }));
    }
    shards
}

impl ScanOutcome {
    fn json_data(&self) -> Value {
        let mut errors = self.errors.clone();
        let shards = parse_shard_results(&self.evidence, &mut errors);
        for shard in &shards {
            let arch = shard["arch"].as_str().unwrap_or("?");
            let selector = shard["selector"].as_str().unwrap_or("?");
            for error in shard["errors"].as_array().into_iter().flatten() {
                if let Some(text) = error.as_str() {
                    errors.push(format!("{arch} {selector}: {text}"));
                }
            }
        }
        let summary_path = self.evidence.join("summary.txt");
        let summary = if summary_path.is_file() {
            match fs::read_to_string(&summary_path) {
                Ok(text) => Some(text),
                Err(error) => {
                    errors.push(format!(
                        "cannot read summary.txt at {}: {error}",
                        summary_path.display()
                    ));
                    None
                }
            }
        } else {
            None
        };
        let results_path = self.evidence.join("results.csv");
        let manifest_path = self.evidence.join("manifest.json");
        json!({
            "mode": self.mode,
            "evidence": self.evidence.display().to_string(),
            "run_id": self.run_id,
            "plan_id": self.plan_id,
            "resumed_from": self.resumed_from,
            "source_results_csv": self.source_results_csv.as_ref().map(|path| path.display().to_string()),
            "exit_code": self.exit.code,
            "exit_class": self.exit.class,
            "no_unfinished_shards": self.no_unfinished_shards,
            "errors": errors,
            "requests": self.requests.iter().map(shard_request_json).collect::<Vec<_>>(),
            "shards": shards,
            "summary": summary,
            "summary_path": summary_path.is_file().then(|| summary_path.display().to_string()),
            "results_csv": results_path.is_file().then(|| results_path.display().to_string()),
            "manifest_path": manifest_path.is_file().then(|| manifest_path.display().to_string()),
            "process_log": self.evidence.join(PROCESS_LOG).display().to_string(),
        })
    }
}

fn scan_failure_data(
    mode: &str,
    evidence: Option<&Path>,
    errors: Vec<String>,
    source_results_csv: Option<&Path>,
    resumed_from: Option<&str>,
    requests: Option<&[Shard]>,
) -> Value {
    let Some(out) = evidence else {
        return output::scan_failure(mode, None, &errors);
    };
    let manifest = fs::read(out.join("manifest.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let run_id = manifest
        .as_ref()
        .and_then(|value| value.get("run_id"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let plan_id = manifest
        .as_ref()
        .and_then(|value| value.get("plan_id"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let resumed_from = resumed_from.map(str::to_owned).or_else(|| {
        manifest
            .as_ref()
            .and_then(|value| value.get("resume_from"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    let source_results_csv = source_results_csv.map(Path::to_path_buf).or_else(|| {
        manifest
            .as_ref()
            .and_then(|value| value.get("resumed_from"))
            .and_then(Value::as_str)
            .map(PathBuf::from)
    });
    let requests = requests
        .map(<[Shard]>::to_vec)
        .or_else(|| {
            manifest
                .as_ref()
                .and_then(|value| value.get("requests"))
                .and_then(|value| serde_json::from_value::<Vec<Shard>>(value.clone()).ok())
        })
        .unwrap_or_default();
    ScanOutcome {
        mode: if mode == "resume" { "resume" } else { "scan" },
        evidence: out.to_path_buf(),
        run_id,
        plan_id,
        resumed_from,
        source_results_csv,
        requests,
        exit: ExitStatus::infrastructure(1),
        errors,
        no_unfinished_shards: false,
    }
    .json_data()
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
    pub quiet: bool,
    pub verbose: bool,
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
        log_captured_process(
            out,
            &format!("--listing {}", self.arches.join(" ")),
            &output.stdout,
            &output.stderr,
            self.verbose,
        )?;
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
    ) -> Result<(Child, Option<ChildReaders>)> {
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
        cmd.stdin(Stdio::null());
        let context = format!("分片 [{} {}]", shard.arch, shard.selector);
        let (child, readers) = spawn_logged_child(&mut cmd, log, self.verbose, &context, |cmd| {
            lease.spawn(cmd)
        })?;
        Ok((child, readers))
    }

    #[cfg(test)]
    pub(crate) fn execute(self, root: &Path) -> Result<ExitCode> {
        self.execute_with_json(root, false)
    }

    pub(crate) fn execute_with_json(self, root: &Path, json: bool) -> Result<ExitCode> {
        let mode = if self.resume.is_some() {
            "resume"
        } else {
            "scan"
        };
        let quiet = self.quiet;
        let verbose = self.verbose;
        let mut evidence: Option<PathBuf> = None;
        let mut failure_source_csv: Option<PathBuf> = None;
        let mut failure_resumed_from: Option<String> = None;
        let mut failure_requests: Option<Vec<Shard>> = None;
        let outcome = (|| -> Result<ScanOutcome> {
            self.require_public_disk_snapshot()?;
            signals::reset();
            signals::install();
            let initial = lifecycle::identity(root, &[])?;
            let resume = self.resume_file()?;
            failure_source_csv = resume.clone();
            fs::create_dir_all(&self.base)?;
            let id = lifecycle::uuid_hex()?;
            let out = self.base.canonicalize()?.join(format!("shards-{id}"));
            fs::create_dir(&out)?;
            evidence = Some(out.clone());
            if !quiet {
                eprintln!("[{mode}] 证据目录：{}", out.display());
            }
            let source_results_csv = resume.clone();
            let mut manifest = lifecycle::prepare_scan(root, &out, &self.inputs)?;
            let mut resume_plan = None;
            let mut resumed_from = None;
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
                resumed_from = old["run_id"].as_str().map(str::to_owned);
                failure_resumed_from = resumed_from.clone();
                manifest["resume_csv_sha256"] = json!(format!(
                    "{:x}",
                    sha2::digest::Output::<sha2::Sha256>::from(lifecycle::file_hash(csv)?)
                ));
                failure_requests = Some(requests.clone());
                resume_plan = Some(requests);
            }
            if !quiet {
                eprintln!(
                    "[{mode}] 正在读取公开盘分片清单（{}）",
                    self.arches.join(", ")
                );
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
                shard_plan::select_shards(
                    &discovered,
                    self.arches,
                    &self.selectors,
                    self.batch_size,
                )?
            };
            if tasks.is_empty() {
                ensure!(resume.is_some(), "no shards selected");
                return Ok(ScanOutcome {
                    mode,
                    evidence: out,
                    run_id: None,
                    plan_id: None,
                    resumed_from,
                    source_results_csv,
                    requests: Vec::new(),
                    exit: ExitStatus::SUCCESS,
                    errors: Vec::new(),
                    no_unfinished_shards: true,
                });
            }
            if !quiet {
                eprintln!("[{mode}] 共 {} 个分片任务，并发 {}", tasks.len(), self.jobs);
            }
            let plan = json!({
                "run_id": id, "mode": "shards", "resumed_from": resume,
                "command": env::args().collect::<Vec<_>>(),
                "jobs": self.jobs, "requests": &tasks, "builds": {},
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
            let signal = signals::received();
            if signal != 0 {
                return Ok(ScanOutcome {
                    mode,
                    evidence: out,
                    run_id: Some(id),
                    plan_id: None,
                    resumed_from,
                    source_results_csv,
                    requests: tasks,
                    exit: interrupted_status(signal),
                    errors: vec![format!("shard execution interrupted (signal {signal})")],
                    no_unfinished_shards: false,
                });
            }
            if !quiet {
                eprintln!("[{mode}] 正在构建可复用内核（{}）", self.arches.join(", "));
            }
            append_process_marker(&out, &format!("--build {}", self.arches.join(" ")))?;
            let build_started = Instant::now();
            let build_command = self.operation(&out, "--build");
            let build_heartbeat = Heartbeat::new(
                !quiet,
                build_started,
                format!("{mode} 构建可复用内核（{}）", self.arches.join(", ")),
            );
            let build = run_logged(
                build_command,
                &out.join(PROCESS_LOG),
                true,
                verbose,
                None,
                build_heartbeat,
                |command| command.spawn(),
            )?;
            if !quiet {
                let state = if build.success() {
                    "构建完成".to_owned()
                } else {
                    format!("构建失败（退出码 {}）", lifecycle::status_code(build))
                };
                eprintln!(
                    "[{mode}] {state}，耗时 {:.2}s",
                    build_started.elapsed().as_secs_f64()
                );
            }
            let signal = signals::received();
            if signal != 0 {
                return Ok(ScanOutcome {
                    mode,
                    evidence: out,
                    run_id: Some(id),
                    plan_id: None,
                    resumed_from,
                    source_results_csv,
                    requests: tasks,
                    exit: interrupted_status(signal),
                    errors: vec![format!("shard build interrupted (signal {signal})")],
                    no_unfinished_shards: false,
                });
            }
            if !build.success() {
                let code = lifecycle::status_code(build) as u8;
                return Ok(ScanOutcome {
                    mode,
                    evidence: out,
                    run_id: Some(id),
                    plan_id: None,
                    resumed_from,
                    source_results_csv,
                    requests: tasks,
                    exit: ExitStatus::infrastructure(code),
                    errors: vec![format!("shard build failed (exit code {code})")],
                    no_unfinished_shards: false,
                });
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
            let request_shards = tasks.clone();
            let dispatch_result = self.dispatch(&out, &built, tasks, mode);
            if !quiet {
                eprintln!("[{mode}] 正在执行收尾检查（finish）");
            }
            append_process_marker(&out, "--finish")?;
            let finish_started = Instant::now();
            let finish_command = self.operation(&out, "--finish");
            let finish_heartbeat =
                Heartbeat::new(!quiet, finish_started, format!("{mode} 收尾检查（finish）"));
            let finish_result = run_logged(
                finish_command,
                &out.join(PROCESS_LOG),
                true,
                verbose,
                None,
                finish_heartbeat,
                |command| command.spawn(),
            );
            ensure!(
                lifecycle::identity(root, &[])? == initial,
                "source changed during shard execution"
            );
            let finish = finish_result?;
            if !quiet {
                let state = if finish.success() {
                    "收尾检查完成".to_owned()
                } else {
                    format!("收尾检查失败（退出码 {}）", lifecycle::status_code(finish))
                };
                eprintln!(
                    "[{mode}] {state}，耗时 {:.2}s",
                    finish_started.elapsed().as_secs_f64()
                );
            }
            let mut outcome_errors = Vec::new();
            let mut exit = dispatch_result?;
            if let Ok(bytes) = fs::read(out.join("manifest.json"))
                && let Ok(value) = serde_json::from_slice::<Value>(&bytes)
                && let Some(reason) = value.get("abort_reason").and_then(Value::as_str)
            {
                outcome_errors.push(format!("abort_reason: {reason}"));
            }
            if !finish.success() {
                let finish_code = lifecycle::status_code(finish);
                outcome_errors.push(format!("shard finish failed (exit code {finish_code})"));
                exit = apply_finish_failure(exit, true);
            }
            Ok(ScanOutcome {
                mode,
                evidence: out,
                run_id: Some(id),
                plan_id: None,
                resumed_from,
                source_results_csv,
                requests: request_shards,
                exit,
                errors: outcome_errors,
                no_unfinished_shards: false,
            })
        })();
        match outcome {
            Ok(outcome) => {
                let data = outcome.json_data();
                let summary = presentation::render_scan(&data);
                if json {
                    if !quiet {
                        eprint!("{summary}");
                    } else if outcome.exit.code != 0
                        && let Some(errors) = data["errors"].as_array()
                    {
                        for error in errors {
                            if let Some(text) = error.as_str() {
                                eprintln!("错误：{text}");
                            }
                        }
                    }
                    output::emit(&data)?;
                } else {
                    print!("{summary}");
                    io::stdout().flush()?;
                    if outcome.exit.code != 0 {
                        let errors = data["errors"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>();
                        if errors.is_empty() {
                            eprintln!("{mode} 未完成（退出码 {}）", outcome.exit.code);
                        } else {
                            eprintln!(
                                "{mode} 未完成（退出码 {}）：{}",
                                outcome.exit.code,
                                errors.join("；")
                            );
                        }
                    }
                }
                Ok(ExitCode::from(outcome.exit.code))
            }
            Err(error) => {
                let message = format!("{error:#}");
                let data = scan_failure_data(
                    mode,
                    evidence.as_deref(),
                    vec![message.clone()],
                    failure_source_csv.as_deref(),
                    failure_resumed_from.as_deref(),
                    failure_requests.as_deref(),
                );
                if json {
                    eprintln!("{message}");
                    if !quiet {
                        eprint!("{}", presentation::render_scan(&data));
                    } else {
                        eprintln!("错误：{message}");
                    }
                    output::emit(&data)?;
                } else {
                    print!("{}", presentation::render_scan(&data));
                    io::stdout().flush()?;
                    eprintln!("{message}");
                }
                Ok(ExitCode::from(1))
            }
        }
    }

    fn dispatch(
        &self,
        out: &Path,
        manifest: &Value,
        tasks: Vec<Shard>,
        mode: &str,
    ) -> Result<ExitStatus> {
        let pool = resources::host_pool()?;
        let reserve = resources::memory_bytes(&self.memory)?;
        let initial_tasks = tasks.len();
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
        let mut heartbeat = Heartbeat::new(
            !self.quiet,
            start,
            format!("{mode} 分片调度：运行中 0 个，待运行 {initial_tasks} 个"),
        );
        let mut sampled = start;
        let mut cpu = cpu_totals()?;
        let mut minimum = u64::MAX;
        let mut completed = 0;
        let mut shard_failed = false;
        let mut launch_failed = false;
        let mut abort = None;
        while !queue.is_empty() || !active.is_empty() {
            heartbeat.set_context(format!(
                "{mode} 分片调度：运行中 {} 个，待运行 {} 个，已完成 {completed} 个",
                active.len(),
                queue.len()
            ));
            heartbeat.tick(Instant::now());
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
                if let Some(readers) = done.io.take() {
                    readers.finish()?;
                }
                let code = stopped.map_or_else(
                    || exit.code().unwrap_or(-exit.signal().unwrap_or(0)),
                    |signal| -signal,
                );
                shard_failed |= !record(
                    &mut results,
                    out,
                    &done,
                    status,
                    code,
                    &mut queue,
                    (!self.quiet).then_some(mode),
                )?;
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
                if !self.quiet {
                    eprintln!(
                        "[{mode}] 开始分片 [{} {}]（并发 {}/{}，待运行 {}）",
                        shard.arch,
                        shard.selector,
                        active.len() + 1,
                        self.jobs,
                        queue.len()
                    );
                }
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
                    Ok((child, readers)) => active.push(Active {
                        shard,
                        child,
                        _lease: lease,
                        timer,
                        ready,
                        io: readers,
                    }),
                    Err(error) => {
                        remove_ready_marker(&ready);
                        eprintln!("[{} {}] 分片启动失败：{error}", shard.arch, shard.selector);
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
                        launch_failed = true;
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
        drop(summary);
        Ok(dispatch_exit_status(
            signals::received(),
            abort.as_ref().map(|(why, _)| *why),
            launch_failed,
            shard_failed,
        ))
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
    io: Option<ChildReaders>,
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
    progress_mode: Option<&str>,
) -> Result<bool> {
    let task = &done.shard;
    let log = out.join(&task.log);
    let elapsed = done.timer.elapsed(Instant::now());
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
            &format!("{:.1}", elapsed.as_secs_f64()),
            task.log.to_str().context("invalid log name")?,
            &task.recovery_of,
            &outcomes,
            &errors,
        ],
    )?;
    if let Some(mode) = progress_mode {
        let state = if status == "finished" && code == 0 {
            "完成".to_owned()
        } else {
            format!("失败（状态 {status}，返回码 {code}）")
        };
        eprintln!(
            "[{mode}] 分片 [{} {}] {state}，耗时 {:.2}s",
            task.arch,
            task.selector,
            elapsed.as_secs_f64()
        );
    }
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
    fn dispatch_and_finish_failure_classification_prioritizes_cancellation_and_infrastructure() {
        assert_eq!(
            dispatch_exit_status(0, None, false, false),
            ExitStatus::SUCCESS
        );
        assert_eq!(
            dispatch_exit_status(0, None, false, true),
            ExitStatus::new(ExitClass::ShardFailure, 1)
        );
        assert_eq!(
            dispatch_exit_status(0, None, true, false),
            ExitStatus::infrastructure(1)
        );
        assert_eq!(
            dispatch_exit_status(0, None, true, true),
            ExitStatus::infrastructure(1)
        );
        // Resource guard/admission aborts are infrastructure failures and take
        // precedence over shard failures, preserving the existing exit code 2.
        assert_eq!(
            dispatch_exit_status(0, Some("resource_guard"), false, true),
            ExitStatus::infrastructure(2)
        );
        assert_eq!(
            dispatch_exit_status(0, Some("resource_admission"), true, true),
            ExitStatus::infrastructure(2)
        );
        // Signals cancel the whole dispatch even if a shard already failed.
        assert_eq!(
            dispatch_exit_status(15, Some("interrupted"), false, true),
            ExitStatus::cancelled(143)
        );
        assert_eq!(
            dispatch_exit_status(15, None, false, true),
            ExitStatus::cancelled(143)
        );
        assert_eq!(
            dispatch_exit_status(0, Some("interrupted"), false, true),
            ExitStatus::cancelled(1)
        );

        let success = ExitStatus::SUCCESS;
        assert_eq!(apply_finish_failure(success, false), success);
        assert_eq!(
            apply_finish_failure(success, true),
            ExitStatus::infrastructure(2)
        );
        let shard = ExitStatus::new(ExitClass::ShardFailure, 1);
        assert_eq!(
            apply_finish_failure(shard, true),
            ExitStatus::infrastructure(1)
        );
        let cancelled = ExitStatus::cancelled(143);
        assert_eq!(
            apply_finish_failure(cancelled, true),
            ExitStatus::cancelled(143)
        );
    }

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
            quiet: false,
            verbose: false,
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
            quiet: false,
            verbose: false,
        };
        let error = scan.require_public_disk_snapshot().unwrap_err();
        assert!(error.to_string().contains("SNAPSHOT=y"), "{error}");
        let code = scan.execute(temp.path())?;
        assert_eq!(code, ExitCode::from(1));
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
