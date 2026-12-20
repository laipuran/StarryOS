use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::ExitCode,
};

use serde_json::{Value, json};
use xtest::{campaign::Campaign, import, ltp, model::Run, output::ExitClass, presentation};

const BOUNDARY: &str =
    "只校验归档证据与清单记录摘要；不重新校验现存 ELF、测试盘、Runner 二进制或 QEMU 环境";
const ASSERTION_KINDS: [&str; 5] = ["TPASS", "TFAIL", "TBROK", "TCONF", "TWARN"];

pub struct Verification {
    data: Value,
    exit_code: u8,
}

impl Verification {
    pub fn exit_code(&self) -> ExitCode {
        ExitCode::from(self.exit_code)
    }

    pub fn data(&self) -> Value {
        self.data.clone()
    }

    pub fn human(&self) -> String {
        render(&self.data)
    }
}

pub fn verify(directory: &Path) -> Verification {
    let canonical = match directory.canonicalize() {
        Ok(path) => path,
        Err(error) => {
            return invalid(
                "invalid",
                directory,
                format!("evidence path cannot be read: {error}"),
            );
        }
    };
    if !canonical.is_dir() {
        return invalid(
            "invalid",
            directory,
            format!("evidence path is not a directory: {}", canonical.display()),
        );
    }
    if canonical.join("campaign.json").is_file() {
        verify_campaign(&canonical)
    } else {
        let attempt = verify_attempt(&canonical, None, None);
        let verdict = attempt["verdict"]
            .as_str()
            .unwrap_or("incomplete")
            .to_owned();
        let (exit_code, exit_class) = verdict_exit(&verdict);
        let first_anomaly = attempt["first_anomaly"].clone();
        let errors = attempt["errors"].clone();
        let coverage = attempt["coverage"].clone();
        Verification {
            data: json!({
                "mode": "verify", "kind": "attempt",
                "directory": canonical.display().to_string(),
                "verdict": verdict, "exit_code": exit_code, "exit_class": exit_class,
                "boundary": boundary(), "first_anomaly": first_anomaly,
                "errors": errors, "coverage": coverage, "attempts": [attempt],
            }),
            exit_code,
        }
    }
}

fn verify_campaign(directory: &Path) -> Verification {
    let campaign = match Campaign::open(directory) {
        Ok(campaign) => campaign,
        Err(error) => return invalid("campaign", directory, format!("{error:#}")),
    };
    let directories = match campaign.attempt_directories(directory) {
        Ok(directories) => directories,
        Err(error) => return invalid("campaign", directory, format!("{error:#}")),
    };
    if directories.is_empty() {
        return invalid(
            "campaign",
            directory,
            "campaign contains no attempts".into(),
        );
    }
    let mut attempts: Vec<Value> = directories
        .iter()
        .map(|attempt| verify_attempt(&attempt.path, Some(attempt.number), Some(&attempt.run_id)))
        .collect();
    let mut errors = Vec::new();
    let mut coverage = json!({"expected": null, "started": 0, "statuses": 0, "complete": null});
    match campaign.rebuild(directory) {
        Ok(built) => {
            for conflict in &built.conflicts {
                if let Some((run_id, detail)) = conflict.split_once(": ")
                    && let Some(attempt) = attempts
                        .iter_mut()
                        .find(|attempt| attempt["run_id"].as_str() == Some(run_id))
                {
                    mark_incomplete(attempt, detail);
                }
                errors.push(conflict.clone());
            }
            let total = built.positions.len();
            let (started, statuses) = (built.started, built.statuses);
            coverage = json!({
                "expected": total, "started": started, "statuses": statuses,
                "complete": total > 0 && started == total && statuses == total,
            });
            if total == 0 || started != total || statuses != total {
                errors.push(format!(
                    "campaign coverage incomplete: expected {total}, started {started}, statuses {statuses}"
                ));
            }
        }
        Err(error) => errors.push(format!("{error:#}")),
    }
    let incomplete = !errors.is_empty()
        || attempts
            .iter()
            .any(|attempt| attempt["verdict"].as_str() == Some("incomplete"));
    let failed = attempts
        .iter()
        .any(|attempt| attempt["verdict"].as_str() == Some("fail"));
    let verdict = if incomplete {
        "incomplete"
    } else if failed {
        "fail"
    } else {
        "pass"
    };
    let (exit_code, exit_class) = verdict_exit(verdict);
    let first_anomaly = attempts
        .iter()
        .map(|attempt| attempt["first_anomaly"].clone())
        .find(|anomaly| !anomaly.is_null())
        .unwrap_or_else(|| {
            errors
                .first()
                .map(|message| plain_anomaly("evidence", message))
                .unwrap_or(Value::Null)
        });
    Verification {
        data: json!({
            "mode": "verify", "kind": "campaign",
            "directory": directory.display().to_string(),
            "verdict": verdict, "exit_code": exit_code, "exit_class": exit_class,
            "boundary": boundary(), "first_anomaly": first_anomaly,
            "errors": errors, "coverage": coverage, "attempts": attempts,
        }),
        exit_code,
    }
}

fn verify_attempt(directory: &Path, number: Option<usize>, expected_run_id: Option<&str>) -> Value {
    match import::load(directory) {
        Ok(run) => inspect_run(run, number, expected_run_id),
        Err(error) => {
            let run_id = expected_run_id
                .map(str::to_owned)
                .or_else(|| {
                    directory
                        .file_name()
                        .and_then(|name| name.to_str())
                        .map(str::to_owned)
                })
                .unwrap_or_default();
            let message = format!("{error:#}");
            let mut anomaly = plain_anomaly("evidence", &message);
            anomaly["run_id"] = json!(run_id.clone());
            anomaly["attempt_number"] = json!(number);
            json!({
                "number": number, "run_id": run_id,
                "directory": directory.display().to_string(),
                "arch": null, "libc": null,
                "verdict": "incomplete", "exit_code": 1,
                "exit_class": ExitClass::InfrastructureFailure.as_str(),
                "first_anomaly": anomaly, "errors": [message],
                "coverage": {"expected": null, "started": 0, "statuses": 0, "complete": null},
                "assertions": default_assertions(), "cleanup": "unknown",
                "launch": {"status": "missing", "elf_sha256": null, "snapshot": null,
                    "qemu_snapshot": null, "elf_recorded": false, "artifact_conflicts_ok": false},
                "source": {"verified": false, "conflict": false},
                "disk": {"image_recorded": false, "replay_image": "not_applicable"},
                "runner": {"cleanup_supported": false},
                "log": null, "start": null, "end": null,
            })
        }
    }
}

fn inspect_run(run: Run, number: Option<usize>, expected_run_id: Option<&str>) -> Value {
    let manifest = &run.manifest;
    let arch = manifest["arch"]
        .as_str()
        .filter(|arch| matches!(*arch, "rv" | "la"))
        .map(str::to_owned)
        .or_else(|| {
            run.attempts
                .first()
                .map(|attempt| attempt.arch.clone())
                .filter(|arch| !arch.is_empty())
        });
    let libc = manifest["replay"]["libc"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| {
            let expected = manifest["expected"].as_object()?;
            (expected.len() == 1)
                .then(|| expected.keys().next().cloned())
                .flatten()
        });
    let run_id = expected_run_id
        .map(str::to_owned)
        .unwrap_or_else(|| run.id.clone());
    let status = presentation::run_exit_status(&run);
    let expected = expected_total(manifest);
    let started = run.attempts.iter().filter(|a| a.start.is_some()).count();
    let statuses = run.attempts.iter().filter(|a| a.exit.is_some()).count();
    let launch_check = manifest["launch_check"].as_str();
    let launch_status = match launch_check {
        Some("passed") => "passed",
        Some(_) => "failed",
        None => "missing",
    };
    let snapshot = match manifest["environment"]["SNAPSHOT"].as_str() {
        Some("y") => Some(true),
        Some(_) => Some(false),
        None => None,
    };
    let qemu = manifest["qemu_command"].as_array();
    let qemu_snapshot = qemu.map(|args| args.iter().any(|arg| arg.as_str() == Some("-snapshot")));
    let expected_qemu = match arch.as_deref() {
        Some("rv") => Some("qemu-system-riscv64"),
        Some("la") => Some("qemu-system-loongarch64"),
        _ => None,
    };
    let recorded_elf = manifest["elf"].as_str();
    let qemu_launch_ok = match (expected_qemu, qemu, recorded_elf) {
        (Some(expected), Some(args), Some(elf)) => {
            args.first().and_then(Value::as_str) == Some(expected)
                && elf.ends_with(".elf")
                && args
                    .iter()
                    .filter(|arg| arg.as_str() == Some("-kernel"))
                    .count()
                    == 1
                && args
                    .iter()
                    .position(|arg| arg.as_str() == Some("-kernel"))
                    .and_then(|index| args.get(index + 1))
                    .and_then(Value::as_str)
                    == Some(elf)
                && qemu_snapshot == Some(true)
        }
        _ => false,
    };
    let elf_sha256 = manifest["elf_sha256"].as_str().map(str::to_owned);
    let elf_recorded = elf_sha256.as_deref().is_some_and(is_hex64);
    let artifact_conflicts_ok = manifest["artifact_conflicts"]
        .as_array()
        .is_some_and(Vec::is_empty);
    let source_conflict = manifest["source_conflict"].as_bool() == Some(true)
        || manifest["patch_sha256"]
            .as_str()
            .is_some_and(|hash| run.files.get("combined.patch").map(String::as_str) != Some(hash));
    let patch_ok = manifest["patch_sha256"]
        .as_str()
        .filter(|hash| is_hex64(hash))
        .is_some_and(|hash| run.files.get("combined.patch").map(String::as_str) == Some(hash));
    let source_verified = run.source_verified && !source_conflict;
    let inputs_ok = fs::read(Path::new(&run.directory).join("inputs.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .is_some_and(|value| value.is_object());
    let host_exit = run.summary["host_exit"].as_i64();
    let guest_status_ok = run.mode != "runner" || run.summary["guest_status"] == json!([0]);
    let image_recorded = manifest["image_sha256"].as_str().is_some_and(is_hex64);
    let replay_expected = !manifest["replay"].is_null()
        || matches!(run.mode.as_str(), "runner" | "guest")
        || run.files.contains_key("replay.img");
    let replay_image = if !replay_expected {
        "not_applicable"
    } else {
        let expected = manifest["extra_disk_sha256"]
            .as_str()
            .map(|value| {
                value
                    .strip_prefix("sha256:")
                    .unwrap_or(value)
                    .to_ascii_lowercase()
            })
            .filter(|value| is_hex64(value));
        match (
            expected.as_deref(),
            run.files.get("replay.img").map(String::as_str),
        ) {
            (None, _) => "unverified",
            (Some(_), None) => "missing",
            (Some(expected), Some(actual)) if actual != expected => "conflict",
            _ => "matched",
        }
    };
    let cleanup_supported = ltp::session_cleanup_supported(manifest);
    let cleaned = run
        .attempts
        .iter()
        .filter(|a| a.cleaned == Some(true))
        .count();
    let failed_cleanup = run
        .attempts
        .iter()
        .filter(|a| a.cleaned == Some(false))
        .count();
    let cleanup = if failed_cleanup > 0 {
        "failed"
    } else if !run.attempts.is_empty() && cleaned == run.attempts.len() {
        "cleaned"
    } else {
        "unknown"
    };

    let mut evidence = Vec::new();
    macro_rules! require {
        ($cond:expr, $msg:literal) => {
            if !$cond {
                evidence.push($msg.to_owned());
            }
        };
        ($cond:expr, $($arg:tt)*) => {
            if !$cond {
                evidence.push(format!($($arg)*));
            }
        };
    }
    require!(
        matches!(run.mode.as_str(), "runner" | "full"),
        "unsupported evidence mode `{}`",
        run.mode
    );
    require!(arch.is_some(), "manifest arch is missing or invalid");
    match expected {
        Some(0) => evidence.push("expected list is empty".into()),
        Some(expected) if started != expected || statuses != expected => evidence.push(format!(
            "coverage incomplete: expected {expected}, started {started}, statuses {statuses}"
        )),
        Some(_) => {}
        None => evidence.push("expected list is missing or invalid".into()),
    }
    require!(
        run.complete == Some(true),
        "execution incomplete: summary.complete is not true"
    );
    require!(
        host_exit == Some(0),
        "summary.host_exit is missing or not 0"
    );
    require!(guest_status_ok, "runner summary.guest_status is not [0]");
    require!(
        launch_check == Some("passed"),
        "launch evidence missing or launch_check is not passed"
    );
    require!(
        snapshot == Some(true),
        "snapshot evidence missing or environment.SNAPSHOT is not y"
    );
    require!(
        qemu_launch_ok,
        "qemu_command must start with the arch QEMU binary, pass -snapshot, and load the recorded .elf via a unique -kernel"
    );
    require!(elf_recorded, "launch evidence missing loaded ELF digest");
    require!(
        artifact_conflicts_ok,
        "artifact conflicts present or artifact_conflicts is missing"
    );
    require!(inputs_ok, "inputs.json is missing or invalid");
    require!(
        patch_ok,
        "patch_sha256 is missing or does not match combined.patch"
    );
    if !source_verified {
        evidence.push(
            if source_conflict {
                "source conflict"
            } else {
                "source is not verified"
            }
            .into(),
        );
    }
    require!(image_recorded, "disk evidence missing image digest");
    if matches!(replay_image, "conflict" | "missing" | "unverified") {
        evidence.push(format!("replay disk evidence {replay_image}"));
    }
    require!(
        cleanup_supported,
        "runner evidence missing or source digest is not reviewed"
    );
    if cleanup != "cleaned" {
        evidence.push(format!("cleanup evidence is {cleanup}"));
    }
    require!(
        !run.attempts.iter().any(|a| a.outcome() == "conflict"),
        "case outcome conflict"
    );
    if let Some(expected) = expected_run_id {
        require!(
            run.id == expected,
            "run id `{}` does not match campaign attempt `{expected}`",
            run.id
        );
    }

    let evidence_ok = evidence.is_empty();
    let infrastructure = status.class == ExitClass::InfrastructureFailure;
    let all_passing = run
        .attempts
        .iter()
        .all(|attempt| attempt.outcome() == "passing");
    let verdict = if !evidence_ok || infrastructure {
        "incomplete"
    } else if status.class == ExitClass::TestFailure || !all_passing {
        "fail"
    } else {
        "pass"
    };
    let (exit_code, exit_class) = verdict_exit(verdict);
    let mut errors = Vec::new();
    let mut seen = BTreeSet::new();
    for message in run.errors.iter().chain(evidence.iter()) {
        if seen.insert(message.clone()) {
            errors.push(message.clone());
        }
    }
    let first_anomaly = if verdict == "pass" {
        Value::Null
    } else {
        run_anomaly(
            &run,
            &run_id,
            number,
            arch.as_deref(),
            libc.as_deref(),
            &evidence,
            infrastructure,
        )
    };
    let mut assertions = default_assertions();
    for kind in ASSERTION_KINDS {
        let count = run.attempts.iter().map(|a| a.count(kind)).sum();
        assertions.insert(kind.to_owned(), count);
    }
    let first_log = run
        .attempts
        .iter()
        .map(|attempt| attempt.log.as_str())
        .find(|log| !log.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            arch.as_ref()
                .map(|arch| format!("{arch}.log"))
                .filter(|name| Path::new(&run.directory).join(name).is_file())
        });
    json!({
        "number": number, "run_id": run_id, "directory": run.directory,
        "arch": arch, "libc": libc,
        "verdict": verdict, "exit_code": exit_code, "exit_class": exit_class,
        "first_anomaly": first_anomaly, "errors": errors,
        "coverage": {"expected": expected, "started": started, "statuses": statuses,
            "complete": run.complete},
        "assertions": assertions, "cleanup": cleanup,
        "launch": {"status": launch_status, "elf_sha256": elf_sha256, "snapshot": snapshot,
            "qemu_snapshot": qemu_snapshot, "elf_recorded": elf_recorded,
            "artifact_conflicts_ok": artifact_conflicts_ok},
        "source": {"verified": source_verified, "conflict": source_conflict},
        "disk": {"image_recorded": image_recorded, "replay_image": replay_image},
        "runner": {"cleanup_supported": cleanup_supported},
        "log": first_log,
        "start": run.attempts.iter().filter_map(|a| a.start).min(),
        "end": run.attempts.iter().filter_map(|a| a.end).max(),
    })
}

fn run_anomaly(
    run: &Run,
    run_id: &str,
    number: Option<usize>,
    arch: Option<&str>,
    libc: Option<&str>,
    evidence: &[String],
    infrastructure: bool,
) -> Value {
    let attach = |mut anomaly: Value| -> Value {
        anomaly["run_id"] = json!(run_id);
        anomaly["attempt_number"] = json!(number);
        anomaly["arch"] = json!(arch);
        anomaly["libc"] = json!(libc);
        anomaly
    };
    if let Some(message) = evidence.first() {
        return attach(plain_anomaly("evidence", message));
    }
    if infrastructure && let Some(message) = run.errors.first() {
        return attach(plain_anomaly("evidence", message));
    }
    let directory = Path::new(&run.directory);
    for case in &run.attempts {
        let outcome = case.outcome();
        if outcome == "passing" {
            continue;
        }
        if let Some(failure) = presentation::failure_assertions(directory, case).first() {
            return json!({
                "kind": "assertion_failure",
                "message": format!("{} assertion", failure.kind),
                "run_id": run_id, "attempt_number": number, "arch": arch,
                "libc": case.libc.clone(), "case": case.name.clone(),
                "log": failure.log.clone(), "line": failure.line,
                "location": format!("{}:{}", failure.log, failure.line),
                "text": failure.text.clone().or_else(|| failure.error.clone()),
            });
        }
        let log = (!case.log.is_empty()).then(|| case.log.clone());
        let line = case.start.or(case.end);
        let location = log.as_ref().map(|log| match line {
            Some(line) => format!("{log}:{line}"),
            None => log.clone(),
        });
        return json!({
            "kind": "case_outcome",
            "message": presentation::attempt_summary(case),
            "run_id": run_id, "attempt_number": number, "arch": arch,
            "libc": case.libc.clone(), "case": case.name.clone(),
            "log": log, "line": line, "location": location, "text": null,
        });
    }
    run.test_diagnostics
        .first()
        .map(|message| attach(plain_anomaly("diagnostic", message)))
        .unwrap_or(Value::Null)
}

fn mark_incomplete(attempt: &mut Value, message: &str) {
    if let Some(errors) = attempt["errors"].as_array_mut()
        && !errors.iter().any(|error| error.as_str() == Some(message))
    {
        errors.push(json!(message));
    }
    attempt["verdict"] = json!("incomplete");
    let (exit_code, exit_class) = verdict_exit("incomplete");
    attempt["exit_code"] = json!(exit_code);
    attempt["exit_class"] = json!(exit_class);
    if attempt["first_anomaly"].is_null() {
        let mut anomaly = plain_anomaly("evidence", message);
        anomaly["run_id"] = attempt["run_id"].clone();
        anomaly["attempt_number"] = attempt["number"].clone();
        anomaly["arch"] = attempt["arch"].clone();
        anomaly["libc"] = attempt["libc"].clone();
        attempt["first_anomaly"] = anomaly;
    }
}

fn invalid(kind: &str, directory: &Path, message: String) -> Verification {
    let (exit_code, exit_class) = verdict_exit("incomplete");
    let anomaly = plain_anomaly("evidence", &message);
    Verification {
        data: json!({
            "mode": "verify", "kind": kind,
            "directory": directory.display().to_string(),
            "verdict": "incomplete", "exit_code": exit_code, "exit_class": exit_class,
            "boundary": boundary(), "first_anomaly": anomaly,
            "errors": [message],
            "coverage": {"expected": null, "started": 0, "statuses": 0, "complete": null},
            "attempts": [],
        }),
        exit_code,
    }
}

fn verdict_exit(verdict: &str) -> (u8, &'static str) {
    match verdict {
        "pass" => (0, ExitClass::Success.as_str()),
        "fail" => (2, ExitClass::TestFailure.as_str()),
        _ => (1, ExitClass::InfrastructureFailure.as_str()),
    }
}

fn boundary() -> Value {
    json!({
        "archived_evidence_only": true,
        "current_artifacts_checked": false,
        "note": BOUNDARY,
    })
}

fn plain_anomaly(kind: &str, message: &str) -> Value {
    json!({
        "kind": kind, "message": message,
        "run_id": null, "attempt_number": null, "arch": null, "libc": null,
        "case": null, "log": null, "line": null, "location": null, "text": null,
    })
}

fn expected_total(manifest: &Value) -> Option<usize> {
    let expected = manifest.get("expected")?.as_object()?;
    let mut total = 0;
    for cases in expected.values() {
        let cases = cases.as_array()?;
        if cases.iter().any(|case| case.as_str().is_none()) {
            return None;
        }
        total += cases.len();
    }
    Some(total)
}

fn is_hex64(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn default_assertions() -> BTreeMap<String, usize> {
    ASSERTION_KINDS
        .iter()
        .map(|kind| ((*kind).to_owned(), 0))
        .collect()
}

fn render(data: &Value) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    let kind = match data["kind"].as_str() {
        Some("campaign") => format!(
            "Campaign，{} 个 attempt",
            data["attempts"].as_array().map_or(0, Vec::len)
        ),
        Some("attempt") => "单个 attempt".into(),
        _ => "无效输入".into(),
    };
    let verdict = data["verdict"].as_str().unwrap_or("incomplete");
    let _ = writeln!(out, "证据：{}（{kind}）", text(data, "directory"));
    let _ = writeln!(
        out,
        "判定：{}（{verdict}，退出码 {}）",
        verdict_label(verdict),
        data["exit_code"].as_u64().unwrap_or(1)
    );
    let _ = writeln!(out, "边界：{BOUNDARY}");
    if data["first_anomaly"].is_null() {
        let _ = writeln!(out, "首个异常：无");
    } else {
        let _ = writeln!(out, "首个异常：{}", render_anomaly(&data["first_anomaly"]));
    }
    if (data["kind"].as_str() != Some("attempt")
        || data["attempts"].as_array().is_none_or(Vec::is_empty))
        && let Some(errors) = data["errors"].as_array()
    {
        for error in errors {
            let _ = writeln!(out, "  问题：{}", error.as_str().unwrap_or("-"));
        }
    }
    for attempt in data["attempts"].as_array().into_iter().flatten() {
        let id = match attempt["number"].as_u64() {
            Some(number) => format!("Attempt {number} {}", text(attempt, "run_id")),
            None => format!("证据 {}", text(attempt, "run_id")),
        };
        let verdict = attempt["verdict"].as_str().unwrap_or("incomplete");
        let assertions = ASSERTION_KINDS
            .iter()
            .map(|kind| {
                format!(
                    "{kind}={}",
                    attempt["assertions"]
                        .get(*kind)
                        .and_then(Value::as_u64)
                        .unwrap_or(0)
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let cleanup = match attempt["cleanup"].as_str() {
            Some("cleaned") => "已清组",
            Some("failed") => "清组失败",
            _ => "清组未知",
        };
        let source = match (
            attempt["source"]["conflict"].as_bool(),
            attempt["source"]["verified"].as_bool(),
        ) {
            (Some(true), _) => "冲突",
            (_, Some(true)) => "已验证",
            _ => "未验证",
        };
        let replay = match attempt["disk"]["replay_image"].as_str() {
            Some("matched") => "匹配",
            Some("conflict") => "冲突",
            Some("missing") => "缺失",
            Some("unverified") => "未验证",
            _ => "不适用",
        };
        let runner = if attempt["runner"]["cleanup_supported"].as_bool() == Some(true) {
            "已复核"
        } else {
            "缺失或未复核"
        };
        let _ = writeln!(
            out,
            "{id} [{} {}] 判定：{}（退出码 {}） · 断言 {assertions} · 清组 {cleanup} · 启动 ELF={} 快照={} · 源码={source} · 盘 镜像={} replay.img={replay} · Runner={runner} · 日志 {}",
            attempt["arch"].as_str().unwrap_or("-"),
            attempt["libc"].as_str().unwrap_or("-"),
            verdict_label(verdict),
            attempt["exit_code"].as_u64().unwrap_or(1),
            attempt["launch"]["elf_sha256"].as_str().unwrap_or("未记录"),
            option_bool(attempt["launch"]["snapshot"].as_bool()),
            yes_no(attempt["disk"]["image_recorded"].as_bool() == Some(true)),
            format_log_span(
                attempt["log"].as_str(),
                attempt["start"].as_u64(),
                attempt["end"].as_u64()
            )
        );
    }
    out
}

fn render_anomaly(anomaly: &Value) -> String {
    let message = anomaly["message"].as_str().unwrap_or("-");
    let mut out = match anomaly["case"].as_str() {
        Some(case) => format!("{case}: {message}"),
        None => message.to_owned(),
    };
    if let Some(text) = anomaly["text"].as_str()
        && !out.contains(text)
    {
        out.push_str(&format!("：{text}"));
    }
    if let Some(location) = anomaly["location"].as_str() {
        out.push_str(&format!("（{location}）"));
    }
    out
}

fn verdict_label(verdict: &str) -> &'static str {
    match verdict {
        "pass" => "通过",
        "fail" => "测试失败",
        _ => "证据不完整",
    }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("-")
}

fn format_log_span(log: Option<&str>, start: Option<u64>, end: Option<u64>) -> String {
    let Some(log) = log else {
        return "-".into();
    };
    if start.is_none() && end.is_none() {
        return log.to_owned();
    }
    format!(
        "{log}:{}-{}",
        start.map_or_else(|| "-".into(), |v| v.to_string()),
        end.map_or_else(|| "-".into(), |v| v.to_string())
    )
}

fn option_bool(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "是",
        Some(false) => "否",
        None => "未知",
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "是" } else { "否" }
}
