use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{self, Write as _},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    thread,
    time::Instant,
};

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    campaign::{Campaign, ExecutionPlan},
    model::Run,
    output::{ExitClass, ExitStatus},
    presentation,
    resources::{PortRequest, VmRequest, host_pool, memory_bytes},
    store::Store,
};

use super::{
    PrepareOptions, RunSpec,
    runtime::{
        Heartbeat, PROCESS_LOG, elapsed_text, interrupted, last_nonempty_line, run_logged, signals,
        status_code,
    },
    source::{
        RunContext, WorktreeCleanup, check_source, identify, identity, move_dir,
        preflight_runner_cases, prepare_invocation, remove_prepared_worktrees, uuid_hex,
        verify_launch_inputs,
    },
    timing::{TIMING_FILE, TimingEvent, TimingPhase},
};

#[derive(Clone, Debug, Default)]
pub struct ImportOptions {
    /// `None` disables automatic import for internal callers.
    pub database: Option<PathBuf>,
    /// Whether the database path came from an explicit `--db` argument and
    /// therefore must be repeated in printed query commands.
    pub explicit_database: bool,
    /// Whether the caller explicitly requested `--no-import`.
    pub no_import: bool,
}

#[derive(Clone, Debug)]
pub struct ExecuteOptions<'a> {
    pub results_dir: &'a Path,
    pub quiet: bool,
    pub json: bool,
    pub import: ImportOptions,
}

#[derive(Clone, Debug)]
pub(super) struct ExecutionModeOptions {
    pub(super) stage: PathBuf,
    pub(super) progress: bool,
    pub(super) quiet: bool,
    pub(super) json: bool,
    pub(super) import: ImportOptions,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExecutionImport {
    /// One of `imported`, `failed` or `not_imported`.
    pub status: &'static str,
    pub id: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExecutionAttempt {
    pub number: Option<usize>,
    pub run_id: String,
    pub path: PathBuf,
    pub arch: Option<String>,
    pub libc: Option<String>,
    pub libcs: Vec<String>,
    pub mode: Option<String>,
    pub complete: Option<bool>,
    /// Attempt-level outcome; `incomplete` when evidence is missing or unreadable.
    pub outcome: String,
    pub errors: Vec<String>,
    pub cases: Vec<Value>,
    pub import: ExecutionImport,
    pub report_command: Option<String>,
    /// Raw attempt log when an archived log file is actually present.
    pub log: Option<PathBuf>,
    pub process_log: PathBuf,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExecutionResult {
    pub campaign: PathBuf,
    pub campaign_id: Option<String>,
    pub plan_id: Option<String>,
    pub mode: String,
    pub attempts: Vec<ExecutionAttempt>,
    pub exit: ExitStatus,
    pub errors: Vec<String>,
}

impl ExecutionResult {
    pub fn exit_code(&self) -> ExitCode {
        ExitCode::from(self.exit.code)
    }

    pub fn json_data(&self) -> Value {
        json!({
            "campaign": self.campaign,
            "campaign_id": self.campaign_id,
            "plan_id": self.plan_id,
            "mode": self.mode,
            "exit_code": self.exit.code,
            "exit_class": self.exit.class,
            "errors": self.errors,
            "attempts": self.attempts,
        })
    }
}

fn write_summary(progress: bool, text: &str) {
    if progress {
        print!("{text}");
    } else {
        eprint!("{text}");
    }
}

#[derive(Clone)]
struct AttemptedRun {
    run_id: String,
    number: usize,
    arch: String,
    libc: Option<String>,
}

struct AttemptState {
    number: usize,
    run_id: String,
    path: PathBuf,
    arch: String,
    libc: Option<String>,
    run: Option<Run>,
    load_error: Option<String>,
    launch_error: Option<String>,
    imported_id: Option<String>,
    import_error: Option<String>,
}

impl AttemptedRun {
    fn load_state(&self, dir: &Path, launch_error: Option<String>) -> AttemptState {
        let path = dir.join(&self.run_id);
        match crate::import::load(&path) {
            Ok(run) => AttemptState {
                number: self.number,
                run_id: self.run_id.clone(),
                path,
                arch: self.arch.clone(),
                libc: self.libc.clone(),
                run: Some(run),
                load_error: None,
                launch_error,
                imported_id: None,
                import_error: None,
            },
            Err(error) => AttemptState {
                number: self.number,
                run_id: self.run_id.clone(),
                path,
                arch: self.arch.clone(),
                libc: self.libc.clone(),
                run: None,
                load_error: Some(format!("{error:#}")),
                launch_error,
                imported_id: None,
                import_error: None,
            },
        }
    }
}

fn import_run(database: &Path, run: &Run) -> Result<String> {
    // `execute` runs inside the CLI's Tokio runtime. Use a scoped OS thread so
    // Store's async I/O gets a fresh current-thread runtime without nesting.
    let result = thread::scope(|scope| {
        scope
            .spawn(|| -> Result<String> {
                let runtime = match tokio::runtime::Builder::new_current_thread().build() {
                    Ok(runtime) => runtime,
                    Err(error) => bail!("无法创建索引导入运行时：{error:#}"),
                };
                runtime.block_on(async {
                    let mut store = match Store::open(database).await {
                        Ok(store) => store,
                        Err(error) => {
                            bail!("无法打开索引 {}：{error:#}", database.display())
                        }
                    };
                    store.put(run).await
                })
            })
            .join()
    });
    match result {
        Ok(outcome) => outcome,
        Err(_) => bail!("索引导入线程异常"),
    }
}

fn emit_imported(human: bool, path: &Path, id: &str, display_db: Option<&Path>) -> Result<()> {
    if !human {
        return Ok(());
    }
    let mut out = io::stdout().lock();
    writeln!(out, "已导入：{}", path.display())?;
    writeln!(out, "运行 ID：{id}")?;
    writeln!(out, "  {}", presentation::report_command(id, display_db))?;
    out.flush()?;
    Ok(())
}

pub fn resolve_results_dir(path: &Path) -> Result<PathBuf> {
    fs::create_dir_all(path).with_context(|| format!("无法创建结果根目录：{}", path.display()))?;
    let canonical = path
        .canonicalize()
        .with_context(|| format!("无法规范化结果根目录：{}", path.display()))?;
    ensure!(canonical.is_dir(), "结果根目录不是目录：{}", path.display());
    Ok(canonical)
}

pub fn execute(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    options: ExecuteOptions<'_>,
) -> Result<ExecutionResult> {
    let ExecuteOptions {
        results_dir,
        quiet,
        json,
        import,
    } = options;
    let results_dir = resolve_results_dir(results_dir)?;
    let id = uuid_hex()?;
    let stage = results_dir.join(format!("campaign-{}", id));
    execute_in_mode(
        root,
        spec,
        recover,
        parent_run_id,
        ExecutionModeOptions {
            stage,
            progress: true,
            quiet,
            json,
            import,
        },
    )
}

#[cfg(test)]
pub(crate) fn execute_in(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    stage: PathBuf,
) -> Result<i32> {
    execute_in_mode(
        root,
        spec,
        recover,
        parent_run_id,
        ExecutionModeOptions {
            stage,
            progress: true,
            quiet: false,
            json: false,
            import: ImportOptions::default(),
        },
    )
    .map(|result| result.exit.code as i32)
}

pub(crate) fn execute_in_quiet(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    stage: PathBuf,
) -> Result<i32> {
    // Contest callers consume complete evidence directories directly and still
    // need the old "execution finished" status for complete test failures.
    execute_in_mode(
        root,
        spec,
        recover,
        parent_run_id,
        ExecutionModeOptions {
            stage,
            progress: false,
            quiet: true,
            json: false,
            import: ImportOptions::default(),
        },
    )
    .map(|result| {
        let code = result.exit.code;
        if result.exit.class == ExitClass::TestFailure {
            0
        } else {
            code as i32
        }
    })
}

pub(super) fn execute_in_mode(
    root: &Path,
    spec: &RunSpec,
    recover: Option<&Path>,
    parent_run_id: Option<String>,
    options: ExecutionModeOptions,
) -> Result<ExecutionResult> {
    let ExecutionModeOptions {
        stage,
        progress,
        quiet,
        json,
        import,
    } = options;
    spec.validate()?;
    ensure!(
        matches!(spec.mode.as_str(), "runner" | "full"),
        "invalid execution mode"
    );
    ensure!(!spec.invocations.is_empty(), "empty campaign");
    if recover.is_none() && parent_run_id.is_none() {
        bail!("missing parent task");
    }
    let stage_existed = stage.exists();
    if !stage_existed {
        fs::create_dir_all(stage.parent().context("stage has no parent")?)?;
        fs::create_dir(&stage).with_context(|| stage.display().to_string())?;
    }
    let dir = match recover {
        Some(path) => path.canonicalize()?,
        None => stage.clone(),
    };
    let _lease = File::open(&dir)?;
    _lease.try_lock().context("campaign is busy")?;
    let mut context = RunContext::default();
    let preflight_started = Instant::now();
    let existing = if recover.is_some() {
        let campaign = Campaign::open(&dir)?;
        let coverage = campaign.rebuild(&dir)?;
        ensure!(
            coverage.conflicts.is_empty(),
            "unsafe recovery: {:?}",
            coverage.conflicts
        );
        Some(campaign)
    } else {
        None
    };
    signals::reset();
    signals::install();
    let initial = identity(root, &spec.patches)?;
    context.timings.push(
        TimingEvent::new(TimingPhase::Preflight, preflight_started.elapsed()).stage("initial"),
    );
    let stage_name = stage
        .file_name()
        .context("stage has no name")?
        .to_string_lossy()
        .into_owned();
    let timing_file = if recover.is_some() {
        format!("timings-{stage_name}.json")
    } else {
        TIMING_FILE.to_owned()
    };
    let mut prepared = Vec::new();
    let preparation = (|| -> Result<Option<ExecutionResult>> {
        for (index, invocation) in spec.invocations.iter().enumerate() {
            if let Some(code) = interrupted() {
                let signal = signals::received();
                return Ok(Some(ExecutionResult {
                    campaign: dir.clone(),
                    campaign_id: None,
                    plan_id: None,
                    mode: spec.mode.clone(),
                    attempts: Vec::new(),
                    exit: ExitStatus::cancelled(ExitClass::Cancelled.run_exit_code()),
                    errors: vec![format!("执行被中断（信号 {signal}，退出码 {code}）")],
                }));
            }
            let out = stage.join(format!("{stage_name}-{index}"));
            let prepare_started = Instant::now();
            let prepared_invocation = prepare_invocation(
                root,
                spec,
                invocation,
                &out,
                PrepareOptions {
                    parent_run_id: parent_run_id.as_deref(),
                    quiet,
                    worktree_to_stdout: false,
                    probe: None,
                },
                &mut context,
            )?;
            let work_root = prepared_invocation.work_root;
            let inputs = prepared_invocation.inputs;
            let mut worktree_guard =
                inputs
                    .get("worktree")
                    .and_then(Value::as_str)
                    .map(|path| WorktreeCleanup {
                        root,
                        path: Some(PathBuf::from(path)),
                    });
            ensure!(
                identity(root, &spec.patches)? == initial,
                "source changed during preparation"
            );
            let invocation_prepared = identify(
                spec,
                invocation,
                &out,
                &work_root,
                inputs,
                prepared_invocation.baseline,
            )?;
            ensure!(
                identity(root, &spec.patches)? == initial,
                "source changed during preparation"
            );
            prepared.push(invocation_prepared);
            if let Some(guard) = worktree_guard.as_mut() {
                guard.disarm();
            }
            context.timings.push(
                TimingEvent::new(TimingPhase::Prepare, prepare_started.elapsed()).target(
                    index,
                    invocation.arch.as_str(),
                    invocation.libc.as_deref(),
                ),
            );
        }
        if spec.mode == "runner" {
            let preflight_started = Instant::now();
            let preflight = preflight_runner_cases(spec, &prepared);
            context.timings.push(
                TimingEvent::new(TimingPhase::Preflight, preflight_started.elapsed())
                    .stage("runner_cases"),
            );
            preflight?;
            ensure!(
                identity(root, &spec.patches)? == initial,
                "source changed during preparation"
            );
        }
        Ok(None)
    })();
    match preparation {
        Ok(None) => {}
        Ok(Some(result)) => {
            remove_prepared_worktrees(root, &prepared);
            if !stage_existed {
                drop(_lease);
                let _ = fs::remove_dir_all(&stage);
            }
            if let Some(message) = result.errors.first() {
                eprintln!("执行未完成（退出码 1）：{message}");
            }
            return Ok(result);
        }
        Err(error) => {
            remove_prepared_worktrees(root, &prepared);
            if !stage_existed {
                drop(_lease);
                let _ = fs::remove_dir_all(&stage);
            }
            return Err(error);
        }
    }
    let timings = &mut context.timings;
    let values: Vec<Value> = prepared
        .iter()
        .map(|item| item.inputs.clone().context("missing prepared inputs"))
        .collect::<Result<_>>()?;
    let plan = ExecutionPlan::prepared(&spec.mode, initial, &values)?;
    let campaign = if let Some(campaign) = existing {
        campaign
    } else {
        let id = values[0]["parent_run_id"]
            .as_str()
            .context("missing parent task")?;
        Campaign::create(&dir, id.into(), plan.clone())?
    };
    let stdout_human = progress && !json;
    let import_database = import.database.as_deref();
    let display_db = import_database.filter(|_| import.explicit_database);
    if stdout_human {
        println!("Campaign: {}", dir.display());
    } else {
        eprintln!("Campaign: {}", dir.display());
    }
    let emit_progress = progress && !quiet;
    let pending = campaign.recovery(&dir, &plan)?;
    let total_groups = pending.len();
    let mut interrupted_launch = false;
    let mut host_failure = None;
    let mut source_conflict = false;
    let mut launch_failure: Option<(String, String)> = None;
    let mut states = Vec::<AttemptState>::new();
    for (group_index, mut assignment) in pending.into_iter().enumerate() {
        let group_number = group_index + 1;
        if interrupted().is_some() {
            interrupted_launch = true;
            break;
        }
        ensure!(
            identity(root, &spec.patches)? == initial,
            "source changed before launch"
        );
        let index = assignment.invocation;
        let invocation = &spec.invocations[index];
        let mut inputs = prepared[index]
            .inputs
            .take()
            .context("invocation already launched")?;
        let id = inputs["run_id"]
            .as_str()
            .context("missing run ID")?
            .to_owned();
        ensure!(
            id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid run ID"
        );
        assignment.run_id = id.clone();
        campaign.validate_assignment(&assignment)?;
        let pre_launch_started = Instant::now();
        let verification = verify_launch_inputs(&prepared[index], &plan, index, timings);
        timings.push(
            TimingEvent::new(TimingPhase::PreLaunch, pre_launch_started.elapsed())
                .target(index, invocation.arch.as_str(), invocation.libc.as_deref())
                .group(group_number),
        );
        verification?;
        let item = &prepared[index];
        ensure!(
            !matches!(
                check_source(&mut inputs, &item.root, &item.out, "launch").as_str(),
                "conflict" | "unknown"
            ),
            "prepared source changed or cannot be verified"
        );
        if interrupted().is_some() {
            interrupted_launch = true;
            break;
        }
        let port = match (
            invocation.arch.as_str(),
            item.resources["HOSTFWD_PORT"].as_str(),
        ) {
            ("la", "") => PortRequest::Auto,
            ("la", value) => PortRequest::Fixed(value.parse().context("invalid HOSTFWD_PORT")?),
            _ => PortRequest::Disabled,
        };
        let memory = memory_bytes(&item.resources["MEM"])?;
        let request = if spec.timing_exclusive {
            VmRequest::timing_exclusive(memory, port)
        } else {
            VmRequest::normal(memory, port)
        };
        let lease = host_pool()?.try_acquire_vm(request)?;
        let out = dir.join(&id);
        ensure!(
            !out.exists(),
            "run directory already exists: {}",
            out.display()
        );
        move_dir(&prepared[index].out, &out)?;
        campaign.register(&dir, &assignment, inputs)?;
        let attempt = AttemptedRun {
            run_id: id.clone(),
            number: assignment.number,
            arch: invocation.arch.clone(),
            libc: invocation.libc.clone(),
        };
        let mut command = Command::new("bash");
        command
            .current_dir(&item.root)
            .arg("scripts/container.sh")
            .arg("env")
            .arg("RUSTUP_AUTO_INSTALL=0")
            .arg(format!("RUSTUP_TOOLCHAIN={}", item.toolchain))
            .arg("SNAPSHOT=y");
        for (key, value) in &item.resources {
            if key == "HOSTFWD_PORT"
                && let Some(port) = lease.port()
            {
                command.arg(format!("HOSTFWD_PORT={port}"));
                continue;
            }
            command.arg(format!("{key}={value}"));
        }
        command
            .arg("python3")
            .arg("-B")
            .arg("scripts/full_run.py")
            .arg("--run")
            .arg(&invocation.arch)
            .arg(&plan.revision)
            .arg(&item.image)
            .env("CONTAINER_TEST_RESULTS_DIR", &out)
            .env_remove("TEST_RESUME_FROM");
        let process_log = out.join(PROCESS_LOG);
        let selected_cases: usize = assignment.ordinals.values().map(Vec::len).sum();
        let label = match &invocation.libc {
            Some(libc) => format!("{} {libc}", invocation.arch),
            None => format!("{} full", invocation.arch),
        };
        if emit_progress {
            eprintln!(
                "[{label}] 第 {group_number}/{total_groups} 组：开始执行 {selected_cases} 个用例"
            );
        }
        let started = Instant::now();
        let mut launch_error_this = None;
        let mut stop_after_attempt = false;
        let heartbeat = Heartbeat::new(
            emit_progress,
            started,
            format!(
                "{mode} 第 {group_number}/{total_groups} 组 [{label}] 等待容器与 QEMU 子进程",
                mode = spec.mode
            ),
        );
        let execution = run_logged(
            command,
            &process_log,
            false,
            spec.verbose,
            None,
            heartbeat,
            |command| lease.spawn(command),
        );
        let execution_elapsed = started.elapsed();
        timings.push(
            TimingEvent::new(TimingPhase::Execute, execution_elapsed)
                .target(index, invocation.arch.as_str(), invocation.libc.as_deref())
                .group(group_number),
        );
        match execution {
            Ok(status) => {
                let elapsed = execution_elapsed;
                let signal = signals::received();
                if emit_progress {
                    let code = status_code(status);
                    let state = if signal != 0 {
                        format!("执行结束（信号 {signal}，退出码 {code}）")
                    } else if status.success() {
                        format!("执行完成（退出码 {code}）")
                    } else {
                        format!("执行失败（退出码 {code}）")
                    };
                    eprintln!(
                        "[{label}] 第 {group_number}/{total_groups} 组：{state}，耗时 {}",
                        elapsed_text(elapsed)
                    );
                }
                let summary = out.join("summary.json");
                if signal != 0 && !summary.try_exists()? {
                    crate::campaign::publish(
                        &summary,
                        &json!({
                            "mode": spec.mode,
                            "complete": false,
                            "host_exit": status_code(status),
                            "host_signal": signal,
                            "errors": [format!("host interrupted by signal {signal}")],
                        }),
                    )?;
                }
                if identity(root, &spec.patches)? != initial {
                    source_conflict = true;
                    stop_after_attempt = true;
                } else if interrupted().is_some() {
                    interrupted_launch = true;
                    stop_after_attempt = true;
                } else if !status.success() {
                    host_failure = Some(status_code(status));
                    stop_after_attempt = true;
                }
            }
            Err(error) => {
                if emit_progress {
                    eprintln!(
                        "[{label}] 第 {group_number}/{total_groups} 组：启动或执行失败（耗时 {}）",
                        elapsed_text(execution_elapsed)
                    );
                }
                let message = format!("{error:#}");
                launch_failure = Some((id.clone(), message.clone()));
                launch_error_this = Some(message);
                stop_after_attempt = true;
            }
        }
        let mut state = attempt.load_state(&dir, launch_error_this);
        if let Some(database) = import_database {
            if let Some(run) = state.run.as_ref() {
                match import_run(database, run) {
                    Ok(imported_id) => state.imported_id = Some(imported_id),
                    Err(error) => state.import_error = Some(format!("{error:#}")),
                }
            } else if let Some(error) = &state.load_error {
                state.import_error = Some(format!("证据无法解析：{error}"));
            }
            if let Some(imported_id) = state.imported_id.as_deref() {
                emit_imported(stdout_human, &state.path, imported_id, display_db)?;
            }
        }
        states.push(state);
        if stop_after_attempt {
            break;
        }
    }

    let load_errors: Vec<_> = states
        .iter()
        .filter_map(|state| {
            state
                .load_error
                .as_ref()
                .map(|error| (state.run_id.clone(), state.path.clone(), error.clone()))
        })
        .collect();
    let import_failed = states.iter().any(|state| state.import_error.is_some());
    // Exit contract: success = complete and all attempts passing/skipped/
    // partial_skip; test_failure = complete execution with failed/timeout/
    // warning/no_assertions/cleanup_unknown/conflict outcomes; cancelled =
    // interrupted by host signal (process exit code stays 1); infrastructure_
    // failure = incomplete execution, infrastructure/subprocess error, source
    // conflict, missing manifest or unparseable evidence.
    let mut class = ExitClass::Success;
    if interrupted_launch {
        class = class.combine(ExitClass::Cancelled);
    }
    if host_failure.is_some()
        || source_conflict
        || launch_failure.is_some()
        || !load_errors.is_empty()
        || import_failed
    {
        class = class.combine(ExitClass::InfrastructureFailure);
    }
    for run in states.iter().filter_map(|state| state.run.as_ref()) {
        class = class.combine(presentation::run_exit_status(run).class);
    }
    let exit = ExitStatus::new(class, class.run_exit_code());
    let code = exit.code;
    let mut reasons = Vec::new();
    if code == 1 {
        if interrupted_launch {
            reasons.push("执行被中断".to_owned());
        }
        if let Some(exit) = host_failure {
            reasons.push(format!("宿主子进程退出码 {exit}"));
        }
        if source_conflict {
            reasons.push("源树在启动期间发生变化".to_owned());
        }
        if let Some((_, message)) = &launch_failure {
            reasons.push(format!("执行启动或执行失败：{message}"));
        }
        if !load_errors.is_empty() {
            reasons.push("运行证据无法解析".to_owned());
        }
        if import_failed {
            reasons.push("自动索引导入失败".to_owned());
        }
        if states
            .iter()
            .filter_map(|state| state.run.as_ref())
            .any(|run| run.complete != Some(true))
        {
            reasons.push("测试覆盖不完整".to_owned());
        }
        if reasons.is_empty() {
            reasons.push("执行异常或证据不完整".to_owned());
        }
    }
    let mut summary = String::new();
    for run in states.iter().filter_map(|state| state.run.as_ref()) {
        summary.push_str(&presentation::render_run(run));
    }
    for (id, path, error) in &load_errors {
        let _ = writeln!(
            summary,
            "运行 {id}：证据无法解析：{error}（证据目录 {}）",
            path.display()
        );
    }
    if import_database.is_some() {
        // Successful attempt imports are printed immediately as each attempt
        // finishes; keep only failures in the final summary.
        for state in &states {
            if state.imported_id.is_none()
                && let Some(error) = &state.import_error
            {
                let _ = writeln!(summary, "索引导入失败：{}：{error}", state.path.display());
            }
        }
    } else if import.no_import {
        let _ = writeln!(
            summary,
            "未自动导入索引（--no-import）；原始证据保留在 {}",
            dir.display()
        );
    }
    let _ = writeln!(
        summary,
        "结果：{}（退出码 {code}）",
        presentation::exit_status_text(code)
    );
    write_summary(stdout_human, &summary);

    if code == 1 {
        eprintln!("执行未完成（退出码 1）：{}", reasons.join("；"));
        for state in &states {
            let log = state.path.join(PROCESS_LOG);
            if log.exists() {
                eprintln!("过程日志：{}", log.display());
                if !load_errors.is_empty()
                    && let Some(line) = last_nonempty_line(&log)
                {
                    eprintln!("过程日志末尾：{line}");
                }
            } else {
                eprintln!("过程日志：{}（文件不存在）", log.display());
            }
        }
        if import_failed {
            for state in &states {
                if let Some(error) = &state.import_error {
                    eprintln!(
                        "自动导入失败：运行 {}（证据目录 {}）：{error}",
                        state.run_id,
                        state.path.display()
                    );
                }
            }
            if let Some(database) = import.database.as_deref() {
                let display_db = import.explicit_database.then_some(database);
                eprintln!(
                    "提示：原始证据已保留，但索引不可用于查询；请修复 --db 或权限后执行 `{}`。",
                    presentation::import_command(&dir, display_db)
                );
            }
        }
    }
    let attempts = states
        .iter()
        .map(|state| {
            let (arch, libcs, libc, mode, complete, cases, errors) = match &state.run {
                Some(run) => {
                    let libcs = run_libcs(run, state.libc.as_deref());
                    let libc = if libcs.len() == 1 {
                        Some(libcs[0].clone())
                    } else {
                        None
                    };
                    let arch = run.manifest["arch"]
                        .as_str()
                        .map(str::to_owned)
                        .or_else(|| Some(state.arch.clone()));
                    let mode = (!run.mode.is_empty())
                        .then(|| run.mode.clone())
                        .or_else(|| Some(spec.mode.clone()));
                    let cases =
                        presentation::case_records(Path::new(&run.directory), &run.attempts);
                    (
                        arch,
                        libcs,
                        libc,
                        mode,
                        run.complete,
                        cases,
                        run.errors.clone(),
                    )
                }
                None => {
                    let libcs = state.libc.iter().cloned().collect();
                    let errors = state
                        .load_error
                        .as_ref()
                        .map(|error| vec![format!("证据无法解析：{error}")])
                        .unwrap_or_default();
                    (
                        Some(state.arch.clone()),
                        libcs,
                        state.libc.clone(),
                        Some(spec.mode.clone()),
                        None,
                        Vec::new(),
                        errors,
                    )
                }
            };
            let mut errors = errors;
            if let Some(error) = &state.launch_error {
                errors.push(error.clone());
            }
            let outcome = if state.launch_error.is_some() || state.run.is_none() {
                "incomplete".to_owned()
            } else {
                match state
                    .run
                    .as_ref()
                    .map(|run| presentation::run_exit_status(run).class)
                {
                    Some(ExitClass::Success) => "passing",
                    Some(ExitClass::TestFailure) => "failed",
                    _ => "incomplete",
                }
                .to_owned()
            };
            let log = attempt_raw_log(&state.path, &state.arch, state.run.as_ref());
            let import = if let Some(id) = &state.imported_id {
                ExecutionImport {
                    status: "imported",
                    id: Some(id.clone()),
                    error: None,
                }
            } else if let Some(error) = &state.import_error {
                ExecutionImport {
                    status: "failed",
                    id: None,
                    error: Some(error.clone()),
                }
            } else if import.database.is_some()
                && let Some(error) = &state.load_error
            {
                ExecutionImport {
                    status: "failed",
                    id: None,
                    error: Some(format!("证据无法解析：{error}")),
                }
            } else {
                ExecutionImport {
                    status: "not_imported",
                    id: None,
                    error: None,
                }
            };
            let report_command = state
                .imported_id
                .as_ref()
                .map(|id| presentation::report_command(id, display_db));
            ExecutionAttempt {
                number: Some(state.number),
                run_id: state.run_id.clone(),
                path: state.path.clone(),
                arch,
                libc,
                libcs,
                mode,
                complete,
                outcome,
                errors,
                cases,
                import,
                report_command,
                log,
                process_log: state.path.join(PROCESS_LOG),
            }
        })
        .collect();
    if recover.is_some() && !stage_existed {
        let _ = fs::remove_dir_all(&stage);
    }
    if let Ok(path) = timings.write(
        &dir,
        &timing_file,
        &spec.mode,
        &campaign.id,
        &campaign.plan_id,
    ) {
        timings.emit(&path);
    }
    Ok(ExecutionResult {
        campaign: dir.clone(),
        campaign_id: Some(campaign.id.clone()),
        plan_id: Some(campaign.plan_id.clone()),
        mode: spec.mode.clone(),
        attempts,
        exit,
        errors: reasons,
    })
}

fn attempt_raw_log(state_path: &Path, arch: &str, run: Option<&Run>) -> Option<PathBuf> {
    if let Some(run) = run
        && let Some(log) = run
            .attempts
            .iter()
            .map(|attempt| attempt.log.as_str())
            .find(|log| !log.is_empty())
    {
        let path = state_path.join(log);
        if path.is_file() {
            return Some(path);
        }
    }
    let candidate = state_path.join(format!("{arch}.log"));
    if candidate.is_file() {
        return Some(candidate);
    }
    let mut logs: Vec<PathBuf> = fs::read_dir(state_path)
        .ok()?
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let name = path.file_name()?.to_str()?;
            (name != PROCESS_LOG && name.ends_with(".log") && path.is_file()).then_some(path)
        })
        .collect();
    logs.sort();
    logs.into_iter().next()
}

fn run_libcs(run: &Run, fallback: Option<&str>) -> Vec<String> {
    let mut present = std::collections::BTreeSet::new();
    if let Some(libc) = run.manifest["replay"]["libc"].as_str() {
        present.insert(libc.to_owned());
    }
    if let Some(expected) = run.manifest["expected"]
        .as_object()
        .or_else(|| run.manifest["planned_expected"].as_object())
    {
        present.extend(expected.keys().cloned());
    }
    if let Some(ltp) = run.summary["ltp"].as_object() {
        present.extend(ltp.keys().cloned());
    }
    for attempt in &run.attempts {
        if !attempt.libc.is_empty() {
            present.insert(attempt.libc.clone());
        }
    }
    if present.is_empty()
        && let Some(libc) = fallback
    {
        present.insert(libc.to_owned());
    }
    let mut ordered = Vec::new();
    for libc in ["musl", "glibc"] {
        if present.remove(libc) {
            ordered.push(libc.to_owned());
        }
    }
    ordered.extend(present);
    ordered
}
