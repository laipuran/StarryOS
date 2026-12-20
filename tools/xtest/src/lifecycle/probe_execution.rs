use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use crate::{
    output::{ExitClass, ExitStatus},
    probe::Builtin,
    resources::{PortRequest, VmRequest, host_pool, memory_bytes},
};

use super::{
    InvocationSpec, PrepareOptions, RunSpec,
    runtime::{
        Heartbeat, PROCESS_LOG, container_id, container_image, interrupted, resources, run_logged,
        signals, status_code, toolchain,
    },
    source::{RunContext, identity, prepare_invocation, uuid_hex},
};

#[derive(Clone, Debug)]
pub struct ProbeOptions {
    pub source: PathBuf,
    pub guest: bool,
    pub cflags: Vec<String>,
}

pub(crate) struct ProbeRun<'a> {
    pub arch: &'a str,
    pub libc: &'a str,
    pub parent_run_id: Option<&'a str>,
    pub limits: Option<(Builtin, Instant)>,
    pub builtin: Option<Builtin>,
    pub verbose: bool,
    pub quiet: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct ProbeTargetResult {
    pub arch: String,
    pub libc: String,
    pub evidence: Option<PathBuf>,
    pub run_id: Option<String>,
    pub source: String,
    pub cflags: Vec<String>,
    pub guest: bool,
    pub builtin: Option<&'static str>,
    pub exit: ExitStatus,
    pub errors: Vec<String>,
    pub diagnostic: Option<String>,
    pub manifest: Value,
    pub summary: Value,
    pub status: Value,
    pub compile: Value,
    pub assertions: Value,
    pub log: Option<PathBuf>,
    pub compile_log: Option<PathBuf>,
    pub process_log: PathBuf,
}

impl ProbeTargetResult {
    pub(crate) fn json_value(&self) -> Value {
        let kind = match (self.builtin, self.guest) {
            (Some(_), _) => "builtin",
            (None, true) => "guest",
            (None, false) => "custom",
        };
        json!({
            "arch": self.arch,
            "libc": self.libc,
            "evidence": self.evidence.as_ref().map(|path| path.display().to_string()),
            "run_id": self.run_id,
            "source": self.source,
            "cflags": self.cflags,
            "guest": self.guest,
            "builtin": self.builtin,
            "kind": kind,
            "exit_code": self.exit.code,
            "exit_class": self.exit.class,
            "errors": self.errors,
            "manifest": self.manifest,
            "summary": self.summary,
            "status": self.status,
            "compile": self.compile,
            "assertions": self.assertions,
            "log": self.log.as_ref().map(|path| path.display().to_string()),
            "compile_log": self.compile_log.as_ref().map(|path| path.display().to_string()),
            "process_log": self.process_log.display().to_string(),
        })
    }
}

fn push_probe_error(errors: &mut Vec<String>, message: String) {
    if !errors.iter().any(|existing| {
        existing == &message || existing.contains(&message) || message.contains(existing)
    }) {
        errors.push(message);
    }
}

fn mark_infrastructure(result: &mut ProbeTargetResult) {
    result.exit = result.exit.combine_class(ExitClass::InfrastructureFailure);
}

fn mark_test_failure(result: &mut ProbeTargetResult) {
    result.exit = result.exit.combine_class(ExitClass::TestFailure);
}

fn read_probe_json(
    out: &Path,
    name: &str,
    required: bool,
    errors: &mut Vec<String>,
) -> Option<Value> {
    let path = out.join(name);
    match fs::read(&path) {
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(value) if value.is_object() => Some(value),
            Ok(_) => {
                push_probe_error(
                    errors,
                    format!("{name} is not a JSON object: {}", path.display()),
                );
                None
            }
            Err(error) => {
                push_probe_error(
                    errors,
                    format!("invalid {name} at {}: {error}", path.display()),
                );
                None
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if required {
                push_probe_error(errors, format!("missing {name}: {}", path.display()));
            }
            None
        }
        Err(error) => {
            push_probe_error(
                errors,
                format!("cannot read {name} at {}: {error}", path.display()),
            );
            None
        }
    }
}

pub(crate) fn execute_probe(
    root: &Path,
    run: ProbeRun<'_>,
    options: &ProbeOptions,
    included: &[PathBuf],
    patches: &[PathBuf],
    json: bool,
) -> Result<ProbeTargetResult> {
    let ProbeRun {
        arch,
        libc,
        parent_run_id,
        limits,
        builtin,
        verbose,
        quiet,
    } = run;
    ensure!(matches!(arch, "rv" | "la"), "invalid architecture: {arch}");
    ensure!(matches!(libc, "musl" | "glibc"), "invalid libc: {libc}");
    ensure!(
        options.source.is_file(),
        "missing probe: {}",
        options.source.display()
    );
    ensure!(
        options.cflags.iter().all(|flag| !flag.is_empty()),
        "probe cflags must be non-empty strings"
    );
    signals::reset();
    signals::install();
    let spec = RunSpec {
        mode: "probe".into(),
        invocations: vec![InvocationSpec {
            arch: arch.into(),
            libc: Some(libc.into()),
            cases: Vec::new(),
        }],
        inputs: included.to_vec(),
        patches: patches.to_vec(),
        timeout: None,
        profile: None,
        timing_exclusive: false,
        verbose: false,
    };
    let initial = identity(root, patches)?;
    let base = Path::new("/tmp/opencode");
    fs::create_dir_all(base)?;
    let mut selected = None;
    for _ in 0..16 {
        let id = uuid_hex()?;
        let candidate = base.join(format!("full-{arch}-{}", &id[..8]));
        if candidate.exists() {
            continue;
        }
        selected = Some(candidate);
        break;
    }
    let out = selected.context("cannot allocate probe evidence directory")?;
    let mut result = ProbeTargetResult {
        arch: arch.into(),
        libc: libc.into(),
        evidence: Some(out.clone()),
        run_id: None,
        source: options.source.display().to_string(),
        cflags: options.cflags.clone(),
        guest: options.guest,
        builtin: builtin.map(Builtin::name),
        exit: ExitStatus::SUCCESS,
        errors: Vec::new(),
        diagnostic: None,
        manifest: Value::Null,
        summary: Value::Null,
        status: json!({
            "complete": null,
            "host_exit": null,
            "guest_status": null,
            "launch_check": null,
            "snapshot": null,
            "qemu_snapshot": false,
        }),
        compile: Value::Null,
        assertions: json!({
            "status": "not_applicable",
            "kind": if options.guest { "guest" } else { "custom" },
            "errors": [],
        }),
        log: Some(out.join(format!("{arch}.log"))),
        compile_log: (!options.guest).then(|| out.join("compile.log")),
        process_log: out.join(PROCESS_LOG),
    };
    let mut should_verify = false;
    let mut host_status_code: Option<u8> = None;
    let outcome = (|| -> Result<()> {
        let pool = host_pool()?;
        pool.check_timing_conflict()?;
        let mut context = RunContext::default();
        let prepared = prepare_invocation(
            root,
            &spec,
            &spec.invocations[0],
            &out,
            PrepareOptions {
                parent_run_id,
                quiet,
                worktree_to_stdout: false,
                probe: Some(options),
            },
            &mut context,
        )?;
        let work_root = prepared.work_root;
        let mut inputs = prepared.inputs;
        result.run_id = inputs
            .get("run_id")
            .and_then(Value::as_str)
            .map(str::to_owned);
        ensure!(
            identity(root, patches)? == initial,
            "source changed during preparation"
        );
        let image = container_image(&work_root)?;
        let image_id = container_id(&image).context("cannot identify container image")?;
        let toolchain = toolchain(&work_root)?;
        let mut resource = resources(None, None);
        if let Some((kind, _)) = limits {
            if kind == Builtin::Pipe && env::var_os("SMP").is_none() {
                resource.insert("SMP".into(), "2".into());
            }
            if arch == "la" && resource["HOSTFWD_PORT"].is_empty() {
                resource.insert(
                    "HOSTFWD_PORT".into(),
                    if kind == Builtin::Pipe {
                        "15542"
                    } else {
                        "5555"
                    }
                    .into(),
                );
            }
        }
        let revision = inputs["revision"]
            .as_str()
            .context("missing revision")?
            .to_owned();
        let object = inputs.as_object_mut().context("invalid prepared inputs")?;
        object.insert("arch".into(), json!(arch));
        object.insert("container_id".into(), json!(image_id));
        object.insert("resources".into(), json!(resource));
        fs::write(out.join("inputs.json"), serde_json::to_vec_pretty(&inputs)?)?;
        ensure!(
            inputs["source_conflict"] != json!(true),
            "cannot verify prepared source"
        );
        let memory = memory_bytes(&resource["MEM"])?;
        let port = match (arch, resource["HOSTFWD_PORT"].as_str()) {
            ("la", "") => PortRequest::Auto,
            ("la", value) => PortRequest::Fixed(value.parse().context("invalid HOSTFWD_PORT")?),
            _ => PortRequest::Disabled,
        };
        let lease = pool.try_acquire_vm(VmRequest::normal(memory, port))?;
        let mut command = Command::new("bash");
        command
            .current_dir(&work_root)
            .arg("scripts/container.sh")
            .arg("env")
            .arg("RUSTUP_AUTO_INSTALL=0")
            .arg(format!("RUSTUP_TOOLCHAIN={toolchain}"))
            .arg("SNAPSHOT=y");
        for (key, value) in &resource {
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
            .arg(arch)
            .arg(&revision)
            .arg(&image)
            .env("CONTAINER_TEST_RESULTS_DIR", &out)
            .env_remove("TEST_RESUME_FROM");
        let started = Instant::now();
        let heartbeat = Heartbeat::new(
            !quiet,
            started,
            format!("probe [{arch} {libc}] 等待容器与客体执行"),
        );
        let status = run_logged(
            command,
            &result.process_log,
            false,
            verbose,
            limits.map(|(_, end)| end),
            heartbeat,
            |command| lease.spawn(command),
        )?;
        if let Some(code) = interrupted() {
            result.exit = ExitStatus::cancelled(code as u8);
            push_probe_error(&mut result.errors, format!("执行被中断（退出码 {code}）"));
            return Ok(());
        }
        ensure!(
            identity(root, patches)? == initial,
            "source changed during launch ({status})"
        );
        if !status.success() {
            let code = status_code(status) as u8;
            result.exit.code = code;
            host_status_code = Some(code);
            return Ok(());
        }
        should_verify = true;
        Ok(())
    })();
    if let Err(error) = outcome {
        let message = format!("{error:#}");
        result.exit = ExitStatus::infrastructure(1);
        result.diagnostic = Some(message.clone());
        push_probe_error(&mut result.errors, message);
    }

    let strict = json || builtin.is_some();
    let mut read_errors = Vec::new();
    let manifest = read_probe_json(&out, "manifest.json", strict, &mut read_errors);
    let summary = read_probe_json(&out, "summary.json", strict, &mut read_errors);
    let compile = if options.guest {
        None
    } else {
        read_probe_json(&out, "compile.json", strict, &mut read_errors)
    };
    let strict_read_failed = strict && !read_errors.is_empty();
    if strict {
        for error in read_errors {
            push_probe_error(&mut result.errors, error);
        }
    }
    if strict_read_failed {
        mark_infrastructure(&mut result);
    }
    result.manifest = manifest.clone().unwrap_or(Value::Null);
    result.summary = summary.clone().unwrap_or(Value::Null);
    result.compile = compile.clone().unwrap_or(Value::Null);
    if result.run_id.is_none() {
        result.run_id = manifest
            .as_ref()
            .and_then(|value| value.get("run_id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
    }
    let qemu_snapshot = manifest
        .as_ref()
        .and_then(|value| value.get("qemu_command"))
        .and_then(Value::as_array)
        .is_some_and(|args| args.iter().any(|arg| arg.as_str() == Some("-snapshot")));
    result.status = json!({
        "complete": summary.as_ref().and_then(|value| value.get("complete")).cloned().unwrap_or(Value::Null),
        "host_exit": summary.as_ref().and_then(|value| value.get("host_exit")).cloned().unwrap_or(Value::Null),
        "guest_status": summary.as_ref().and_then(|value| value.get("guest_status")).cloned().unwrap_or(Value::Null),
        "launch_check": manifest.as_ref().and_then(|value| value.get("launch_check")).cloned().unwrap_or(Value::Null),
        "snapshot": manifest
            .as_ref()
            .and_then(|value| value.get("environment"))
            .and_then(|value| value.get("SNAPSHOT"))
            .cloned()
            .unwrap_or(Value::Null),
        "qemu_snapshot": qemu_snapshot,
        "mode": manifest.as_ref().and_then(|value| value.get("mode")).cloned().unwrap_or(Value::Null),
        "source_conflict": manifest.as_ref().and_then(|value| value.get("source_conflict")).cloned().unwrap_or(Value::Null),
        "artifact_conflicts": manifest.as_ref().and_then(|value| value.get("artifact_conflicts")).cloned().unwrap_or(Value::Null),
    });
    if strict && let Some(value) = &manifest {
        if value.get("arch").and_then(Value::as_str) != Some(arch) {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                format!("probe manifest arch does not match {arch}"),
            );
        }
        if value
            .get("replay")
            .and_then(|replay| replay.get("libc"))
            .and_then(Value::as_str)
            != Some(libc)
        {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                format!("probe manifest libc does not match {libc}"),
            );
        }
        if value.get("mode").and_then(Value::as_str) != Some("guest") {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                "probe manifest mode is not guest".to_owned(),
            );
        }
        if value.get("launch_check").and_then(Value::as_str) != Some("passed") {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                format!(
                    "probe launch_check is not passed: {}",
                    value.get("launch_check").cloned().unwrap_or(Value::Null)
                ),
            );
        }
        if value
            .get("environment")
            .and_then(|environment| environment.get("SNAPSHOT"))
            .and_then(Value::as_str)
            != Some("y")
        {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                "probe manifest does not record SNAPSHOT=y".to_owned(),
            );
        }
        if !qemu_snapshot {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                "probe manifest qemu_command does not contain -snapshot".to_owned(),
            );
        }
        if value
            .get("artifact_conflicts")
            .and_then(Value::as_array)
            .is_none_or(|items| !items.is_empty())
        {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                "probe manifest has artifact conflicts or missing artifact_conflicts".to_owned(),
            );
        }
        if value.get("source_conflict") == Some(&json!(true)) {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                "probe manifest reports a source conflict".to_owned(),
            );
        }
    }
    let guest_nonzero = summary
        .as_ref()
        .and_then(|value| value.get("guest_status"))
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| item.as_i64().is_some_and(|code| code != 0))
        });
    if strict && let Some(value) = &summary {
        if value.get("complete") != Some(&json!(true)) {
            if !guest_nonzero {
                mark_infrastructure(&mut result);
            }
            push_probe_error(
                &mut result.errors,
                format!(
                    "probe summary complete is not true: {}",
                    value.get("complete").cloned().unwrap_or(Value::Null)
                ),
            );
        }
        if value.get("host_exit").and_then(Value::as_i64) != Some(0) {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                format!(
                    "probe host_exit is not 0: {}",
                    value.get("host_exit").cloned().unwrap_or(Value::Null)
                ),
            );
        }
        if value.get("guest_status") != Some(&json!([0])) {
            if guest_nonzero {
                mark_test_failure(&mut result);
            } else {
                mark_infrastructure(&mut result);
            }
            push_probe_error(
                &mut result.errors,
                format!(
                    "unexpected probe guest status: {}",
                    value.get("guest_status").cloned().unwrap_or(Value::Null)
                ),
            );
        }
        match value.get("errors") {
            Some(Value::Array(items)) => {
                if !items.is_empty() && !guest_nonzero {
                    mark_infrastructure(&mut result);
                }
                for item in items {
                    let message = item
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| item.to_string());
                    push_probe_error(&mut result.errors, message);
                }
            }
            Some(other) => {
                mark_infrastructure(&mut result);
                push_probe_error(
                    &mut result.errors,
                    format!("invalid probe summary errors: {other}"),
                );
            }
            None => {
                mark_infrastructure(&mut result);
                push_probe_error(
                    &mut result.errors,
                    "probe summary is missing errors".to_owned(),
                );
            }
        }
    }
    if let Some(code) = host_status_code {
        result.exit = result.exit.combine_class(if guest_nonzero {
            ExitClass::TestFailure
        } else {
            ExitClass::InfrastructureFailure
        });
        if result.exit.code == 0 {
            result.exit.code = code;
        }
    }
    if let Some(value) = &compile {
        if let Some(message) = value
            .get("error")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|message| !message.is_empty())
        {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                format!("probe compilation failed: {message}"),
            );
        } else if let Some(exit) = value.get("exit") {
            if exit.as_i64() != Some(0) {
                mark_infrastructure(&mut result);
                push_probe_error(
                    &mut result.errors,
                    format!("probe compilation failed with exit code {exit}"),
                );
            }
        } else if strict {
            mark_infrastructure(&mut result);
            push_probe_error(
                &mut result.errors,
                "probe compile.json is missing exit".to_owned(),
            );
        }
    }
    let log_path = out.join(format!("{arch}.log"));
    result.log = Some(log_path.clone());
    if strict && !log_path.is_file() {
        mark_infrastructure(&mut result);
        push_probe_error(
            &mut result.errors,
            format!("missing probe log: {}", log_path.display()),
        );
    }
    if let Some(kind) = builtin {
        let mut assertion_errors = Vec::new();
        if !log_path.is_file() {
            mark_infrastructure(&mut result);
            assertion_errors.push(format!("missing probe log: {}", log_path.display()));
        } else {
            match fs::read(&log_path) {
                Ok(bytes) => {
                    let log = String::from_utf8_lossy(&bytes);
                    if let Err(error) = kind.check_assertions(&log) {
                        mark_test_failure(&mut result);
                        assertion_errors.push(format!("{error:#}"));
                    }
                }
                Err(error) => {
                    mark_infrastructure(&mut result);
                    assertion_errors.push(format!(
                        "cannot read probe log {}: {error}",
                        log_path.display()
                    ));
                }
            }
        }
        let passed = assertion_errors.is_empty();
        result.assertions = json!({
            "status": if passed { "passed" } else { "failed" },
            "kind": kind.name(),
            "errors": assertion_errors,
        });
        if !passed {
            for error in &assertion_errors {
                if result
                    .diagnostic
                    .as_ref()
                    .is_none_or(|diagnostic| !diagnostic.contains(error))
                {
                    push_probe_error(&mut result.errors, error.clone());
                }
            }
        }
    } else {
        result.assertions = json!({
            "status": "not_applicable",
            "kind": if options.guest { "guest" } else { "custom" },
            "errors": [],
        });
    }
    if should_verify
        && let Some(kind) = builtin
        && let Err(error) = kind
            .verify_evidence(&out, arch, libc)
            .with_context(|| format!("probe failed: {}", out.display()))
    {
        let message = format!("{error:#}");
        mark_infrastructure(&mut result);
        result.diagnostic = Some(message.clone());
        push_probe_error(&mut result.errors, message);
    }
    if result.exit.class == ExitClass::Success && !result.errors.is_empty() {
        result.exit = ExitStatus::infrastructure(1);
    } else if result.exit.class != ExitClass::Success && result.exit.code == 0 {
        result.exit.code = 1;
    }
    if result.exit.class == ExitClass::Success && result.exit.code != 0 {
        result.exit = ExitStatus::infrastructure(result.exit.code);
    }
    if result.exit.class != ExitClass::Success && result.diagnostic.is_none() {
        if let Some(error) = result.errors.first() {
            result.diagnostic = Some(error.clone());
        } else if let Some(status) = result.status["guest_status"].as_array().filter(|items| {
            items
                .iter()
                .any(|item| item.as_i64().is_some_and(|code| code != 0))
        }) {
            let values = status
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            result.diagnostic = Some(format!("客体退出状态异常：{values}"));
        } else if let Some(error) = result.summary["errors"]
            .as_array()
            .and_then(|items| items.first())
            .and_then(Value::as_str)
        {
            result.diagnostic = Some(error.to_owned());
        } else if let Some(code) = result.status["host_exit"]
            .as_i64()
            .filter(|code| *code != 0)
        {
            result.diagnostic = Some(format!("宿主执行退出码 {code}"));
        } else {
            result.diagnostic = Some(format!("目标执行失败（退出码 {}）", result.exit.code));
        }
    }
    Ok(result)
}
