//! Human-readable projections shared by `xtest report` and execution summaries.
//!
//! `summary.json`, raw logs and JSON query output keep their original fields and
//! semantics. This module only renders the structured [`Run`] / [`Attempt`]
//! model (including outcomes and assertion counts) and locates original failure
//! lines in the archived raw log.

use std::{fmt::Write as _, fs, path::Path, sync::LazyLock};

use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    model::{Attempt, Run},
    output::{ExitClass, ExitStatus},
};

pub const ASSERTION_KINDS: [&str; 5] = ["TPASS", "TFAIL", "TBROK", "TCONF", "TWARN"];
pub const FAILURE_ASSERTION_KINDS: [&str; 3] = ["TFAIL", "TBROK", "TWARN"];
pub const FAILURE_ASSERTION_LIMIT: usize = 5;

static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]").unwrap());

fn clean_log_line(line: &str) -> String {
    ANSI.replace_all(line.trim_end_matches('\r'), "")
        .trim()
        .to_owned()
}

fn shell_argument(value: &str) -> String {
    if !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-./:@+,=".contains(&b))
    {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

fn db_prefix(db: Option<&Path>) -> String {
    db.map(|path| format!(" --db {}", shell_argument(path.to_string_lossy().as_ref())))
        .unwrap_or_default()
}

pub fn report_command(id: &str, db: Option<&Path>) -> String {
    format!("xtest{} report {}", db_prefix(db), shell_argument(id))
}

pub fn import_command(path: &Path, db: Option<&Path>) -> String {
    format!(
        "xtest{} import {}",
        db_prefix(db),
        shell_argument(path.to_string_lossy().as_ref())
    )
}

pub fn completion_text(complete: Option<bool>) -> &'static str {
    match complete {
        Some(true) => "测试完成（执行覆盖完整）",
        Some(false) => "执行未完成（测试覆盖不完整）",
        None => "执行完整性未知",
    }
}

pub fn exit_status_text(code: u8) -> &'static str {
    match code {
        0 => "测试完成，全部用例通过或跳过",
        2 => "测试完成，但存在测试失败",
        _ => "执行未完成、基础设施错误或证据异常",
    }
}

pub fn outcome_text(outcome: &str) -> &'static str {
    match outcome {
        "passing" => "通过",
        "failed" => "失败",
        "timeout" => "超时",
        "incomplete" => "未完成",
        "not_run" => "未运行",
        "conflict" => "证据冲突",
        "no_assertions" => "无断言",
        "cleanup_unknown" => "清组未知",
        "warning" => "告警",
        "skipped" => "跳过",
        "partial_skip" => "部分跳过",
        _ => "未知",
    }
}

pub fn exit_class_text(class: &str) -> &'static str {
    match class {
        "success" => "成功",
        "test_failure" => "测试失败",
        "shard_failure" => "分片执行失败",
        "infrastructure_failure" => "基础设施失败",
        "cancelled" => "已取消",
        _ => "执行失败",
    }
}

fn scan_result_text(mode: &str, class: &str) -> &'static str {
    match (mode, class) {
        ("resume", "success") => "恢复完成，全部分片完成",
        (_, "success") => "扫描完成，全部分片完成",
        (_, "test_failure") => "存在测试失败",
        (_, "shard_failure") => "存在失败分片",
        (_, "cancelled") => "执行已取消",
        _ => "执行未完成或基础设施错误",
    }
}

fn scan_error_matches(errors: &[Value], needle: &str) -> bool {
    errors.iter().any(|error| {
        error
            .as_str()
            .is_some_and(|text| text.to_ascii_lowercase().contains(needle))
    })
}

/// Natural-language summary for `scan`/`resume` default output. The structured
/// JSON document keeps the raw `summary.txt` text and stable fields unchanged.
pub fn render_scan(data: &Value) -> String {
    let mode = data["mode"].as_str().unwrap_or("scan");
    let mode_text = if mode == "resume" { "恢复" } else { "扫描" };
    let code = data["exit_code"].as_u64().unwrap_or(1);
    let class = data["exit_class"]
        .as_str()
        .unwrap_or("infrastructure_failure");
    let errors = data["errors"].as_array().cloned().unwrap_or_default();
    let mut out = String::new();

    if data["no_unfinished_shards"] == true {
        let _ = writeln!(out, "{mode_text}结果：没有未完成任务，无需恢复。");
        if let Some(evidence) = data["evidence"].as_str() {
            let _ = writeln!(out, "  证据目录：{evidence}");
        }
        if let Some(csv) = data["source_results_csv"].as_str() {
            let _ = writeln!(out, "  原结果清单：{csv}");
        }
        let _ = writeln!(
            out,
            "  下一步：无需再次恢复；可查看原结果清单对应的分片日志。"
        );
        let _ = writeln!(
            out,
            "结果：{mode_text}完成，没有未完成任务（退出码 {code}）"
        );
        return out;
    }

    if scan_error_matches(&errors, "build failed") {
        let _ = writeln!(out, "{mode_text}执行未完成：可复用内核构建失败。");
    } else if scan_error_matches(&errors, "finish failed") {
        let _ = writeln!(out, "{mode_text}执行未完成：收尾（finish）失败。");
    } else if mode == "resume"
        && !errors.is_empty()
        && data["shards"].as_array().is_none_or(Vec::is_empty)
    {
        let _ = writeln!(out, "恢复被拒绝：原结果或输入无法安全恢复。");
    } else if class == "cancelled" {
        let _ = writeln!(out, "{mode_text}已取消。");
    }

    let requests = data["requests"].as_array().map_or(0, Vec::len);
    let shards = data["shards"].as_array().cloned().unwrap_or_default();
    let total = shards.len();
    let completed = shards
        .iter()
        .filter(|shard| {
            shard["status"].as_str() == Some("finished") && shard["return_code"].as_i64() == Some(0)
        })
        .count();
    let not_run = shards
        .iter()
        .filter(|shard| {
            shard["status"]
                .as_str()
                .is_some_and(|status| status.starts_with("not_run"))
        })
        .count();
    let failed = total.saturating_sub(completed + not_run);
    let _ = writeln!(
        out,
        "{mode_text}覆盖：结果记录 {total}/{requests} 个计划分片；完成 {completed} 个，失败 {failed} 个，未运行 {not_run} 个"
    );
    for shard in &shards {
        let status = shard["status"].as_str().unwrap_or("unknown");
        let return_code = shard["return_code"]
            .as_i64()
            .map_or_else(|| "未知".to_owned(), |code| code.to_string());
        let success = status == "finished" && return_code == "0";
        if success {
            continue;
        }
        let arch = shard["arch"].as_str().unwrap_or("?");
        let selector = shard["selector"].as_str().unwrap_or("?");
        let log = shard["log_path"]
            .as_str()
            .or_else(|| shard["log"].as_str())
            .filter(|path| !path.is_empty())
            .unwrap_or("无");
        let kind = if status.starts_with("not_run") {
            "未运行分片"
        } else {
            "失败分片"
        };
        let _ = writeln!(
            out,
            "  {kind}：[{arch} {selector}] 状态 {status}，返回码 {return_code}，日志 {log}"
        );
    }
    for error in &errors {
        if let Some(text) = error.as_str() {
            let _ = writeln!(out, "  错误：{text}");
        }
    }
    if let Some(evidence) = data["evidence"].as_str() {
        let _ = writeln!(out, "  证据目录：{evidence}");
    }
    if let Some(process_log) = data["process_log"].as_str() {
        let _ = writeln!(out, "  过程日志：{process_log}");
    }
    if let Some(csv) = data["results_csv"].as_str() {
        let _ = writeln!(out, "  结果清单：{csv}");
    }
    let next = match class {
        "success" => "查看结果清单与各分片日志核对断言结果。".to_owned(),
        "shard_failure" => data["results_csv"].as_str().map_or_else(
            || "查看失败分片日志定位原因，必要时从原结果清单恢复未启动用例。".to_owned(),
            |csv| format!("查看失败分片日志定位原因；必要时从 {csv} 恢复未启动用例。"),
        ),
        "cancelled" => "检查中断原因，使用原结果清单恢复未完成任务。".to_owned(),
        _ if mode == "resume" => {
            "确认原 manifest.json、分片日志、输入与 SNAPSHOT=y 后重新恢复。".to_owned()
        }
        _ => "根据错误、过程日志与分片日志排查后重试。".to_owned(),
    };
    let _ = writeln!(out, "  下一步：{next}");
    let _ = writeln!(
        out,
        "结果：{}（{}，退出码 {code}）",
        scan_result_text(mode, class),
        exit_class_text(class)
    );
    out
}

fn probe_kind_text(builtin: Option<&str>, guest: bool) -> String {
    match (builtin, guest) {
        (Some(kind), _) => format!("内置探针（{kind}）"),
        (None, true) => "客体脚本（guest）".to_owned(),
        (None, false) => "自定义探针".to_owned(),
    }
}

fn probe_result_text(class: ExitClass) -> &'static str {
    match class {
        ExitClass::Success => "通过",
        ExitClass::TestFailure => "失败（测试失败）",
        ExitClass::ShardFailure => "失败（分片执行失败）",
        ExitClass::InfrastructureFailure => "失败（基础设施或证据异常）",
        ExitClass::Cancelled => "已取消",
    }
}

/// Natural-language per-target summary for `probe` default output. Built-in
/// probes keep their dedicated acceptance result; custom/guest probes state
/// that LTP TXXX counts do not apply.
pub(crate) fn render_probe_target(target: &crate::lifecycle::ProbeTargetResult) -> String {
    let kind = probe_kind_text(target.builtin, target.guest);
    let mut out = format!(
        "[{} {}] {kind} · 结果：{}（退出码 {}）\n",
        target.arch,
        target.libc,
        probe_result_text(target.exit.class),
        target.exit.code
    );
    let assertion_status = target.assertions["status"].as_str().unwrap_or("unknown");
    if target.builtin.is_some() {
        let result = match assertion_status {
            "passed" => "通过",
            "failed" => "失败",
            _ => assertion_status,
        };
        let _ = writeln!(out, "  内置专用验收：{result}");
        if assertion_status == "failed"
            && let Some(errors) = target.assertions["errors"].as_array()
        {
            for error in errors {
                if let Some(text) = error.as_str() {
                    let _ = writeln!(out, "    验收错误：{text}");
                }
            }
        }
    } else if target.guest {
        let _ = writeln!(
            out,
            "  断言：不适用（guest 脚本不套用 LTP 断言计数，按客体退出状态判定）"
        );
    } else {
        let _ = writeln!(
            out,
            "  断言：不适用（自定义探针不套用 LTP 断言计数，按编译与客体退出状态判定）"
        );
    }
    let compile_error = target
        .compile
        .get("error")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|message| !message.is_empty());
    if let Some(message) = compile_error {
        let _ = writeln!(out, "  编译错误：{message}");
    } else if target
        .compile
        .get("exit")
        .and_then(Value::as_i64)
        .is_some_and(|code| code != 0)
    {
        let _ = writeln!(out, "  编译错误：编译退出码 {}", target.compile["exit"]);
    }
    for error in &target.errors {
        let _ = writeln!(out, "  原因：{error}");
    }
    if target.errors.is_empty() && target.exit.class != ExitClass::Success {
        let guest_status = target.status["guest_status"].as_array().filter(|items| {
            items
                .iter()
                .any(|item| item.as_i64().is_some_and(|code| code != 0))
        });
        if let Some(status) = guest_status {
            let values = status
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(out, "  原因：客体退出状态异常：{values}");
        } else if let Some(errors) = target.summary["errors"]
            .as_array()
            .filter(|items| !items.is_empty())
        {
            for error in errors {
                let _ = writeln!(out, "  原因：{error}");
            }
        } else if let Some(code) = target.status["host_exit"]
            .as_i64()
            .filter(|code| *code != 0)
        {
            let _ = writeln!(out, "  原因：宿主执行退出码 {code}");
        } else {
            let _ = writeln!(out, "  原因：目标执行失败（退出码 {}）", target.exit.code);
        }
    }
    if let Some(evidence) = &target.evidence {
        let _ = writeln!(out, "  证据目录：{}", evidence.display());
    }
    if target.process_log.is_file() {
        let _ = writeln!(out, "  过程日志：{}", target.process_log.display());
    }
    if let Some(log) = &target.log
        && log.is_file()
    {
        let _ = writeln!(out, "  客体日志：{}", log.display());
    }
    if let Some(log) = &target.compile_log
        && log.is_file()
    {
        let _ = writeln!(out, "  编译日志：{}", log.display());
    }
    out
}

pub fn outcome_is_success(outcome: &str) -> bool {
    matches!(outcome, "passing" | "skipped" | "partial_skip")
}

pub fn outcome_is_test_failure(outcome: &str) -> bool {
    matches!(
        outcome,
        "failed" | "timeout" | "warning" | "no_assertions" | "cleanup_unknown" | "conflict"
    )
}

pub fn needs_details(outcome: &str) -> bool {
    outcome_is_test_failure(outcome) || outcome == "incomplete"
}

pub fn assertion_counts(attempt: &Attempt) -> String {
    ASSERTION_KINDS
        .iter()
        .map(|kind| format!("{kind}={}", attempt.count(kind)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn log_location(attempt: &Attempt) -> String {
    let log = if attempt.log.is_empty() {
        "-"
    } else {
        attempt.log.as_str()
    };
    let start = attempt
        .start
        .map_or_else(|| "-".into(), |line| line.to_string());
    let end = attempt
        .end
        .map_or_else(|| "-".into(), |line| line.to_string());
    format!("{log}:{start}-{end}")
}

pub fn attempt_summary(attempt: &Attempt) -> String {
    let exit = attempt
        .exit
        .map_or_else(|| "-".into(), |code| code.to_string());
    format!(
        "[{} {}] {}: {} {} exit={} {}",
        attempt.arch,
        attempt.libc,
        attempt.name,
        outcome_text(attempt.outcome()),
        assertion_counts(attempt),
        exit,
        log_location(attempt)
    )
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FailureAssertion {
    pub kind: String,
    pub log: String,
    pub line: usize,
    pub text: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailurePreview {
    pub lines: Vec<FailureAssertion>,
    pub total: usize,
}

fn read_log(path: &Path) -> std::result::Result<Vec<String>, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("无法读取原始日志 {}: {error}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.lines().map(clean_log_line).collect())
}

fn recorded_failures(attempt: &Attempt) -> Vec<(String, usize)> {
    let mut recorded = Vec::new();
    for kind in FAILURE_ASSERTION_KINDS {
        for &line in attempt.assertions.get(kind).into_iter().flatten() {
            recorded.push((kind.to_owned(), line));
        }
    }
    recorded.sort_by_key(|(_, line)| *line);
    recorded
}

fn resolve_failure(
    attempt: &Attempt,
    log: &std::result::Result<Vec<String>, String>,
    kind: String,
    line: usize,
) -> FailureAssertion {
    let base = FailureAssertion {
        kind,
        log: attempt.log.clone(),
        line,
        text: None,
        error: None,
    };
    match log {
        Err(error) => FailureAssertion {
            error: Some(error.clone()),
            ..base
        },
        Ok(text) => match line.checked_sub(1).and_then(|index| text.get(index)) {
            Some(value) => FailureAssertion {
                text: Some(value.clone()),
                ..base
            },
            None => FailureAssertion {
                error: Some(format!(
                    "{} 第 {line} 行不存在（共 {} 行）",
                    attempt.log,
                    text.len()
                )),
                ..base
            },
        },
    }
}

pub fn failure_preview(directory: &Path, attempt: &Attempt, limit: usize) -> FailurePreview {
    let recorded = recorded_failures(attempt);
    let total = recorded.len();
    if recorded.is_empty() {
        return FailurePreview {
            lines: Vec::new(),
            total: 0,
        };
    }
    let log = read_log(&directory.join(&attempt.log));
    let lines = recorded
        .into_iter()
        .take(limit)
        .map(|(kind, line)| resolve_failure(attempt, &log, kind, line))
        .collect();
    FailurePreview { lines, total }
}

/// All recorded failure/warning assertions with original line text, without
/// the human summary preview limit.
pub fn failure_assertions(directory: &Path, attempt: &Attempt) -> Vec<FailureAssertion> {
    let recorded = recorded_failures(attempt);
    if recorded.is_empty() {
        return Vec::new();
    }
    let log = read_log(&directory.join(&attempt.log));
    recorded
        .into_iter()
        .map(|(kind, line)| resolve_failure(attempt, &log, kind, line))
        .collect()
}

/// Stable per-case JSON record shared by execution JSON output and later
/// structured commands. It preserves model outcomes, counts, boundaries,
/// failures and errors without changing report/summary semantics.
pub fn case_record(directory: &Path, attempt: &Attempt) -> Value {
    let failures = failure_assertions(directory, attempt)
        .into_iter()
        .map(|item| {
            json!({
                "kind": item.kind,
                "log": item.log,
                "line": item.line,
                "text": item.text,
                "error": item.error,
            })
        })
        .collect::<Vec<_>>();
    json!({
        "name": attempt.name,
        "arch": attempt.arch,
        "libc": attempt.libc,
        "ordinal": attempt.ordinal,
        "outcome": attempt.outcome(),
        "exit": attempt.exit,
        "timeout": attempt.timeout,
        "cleaned": attempt.cleaned,
        "assertions": {
            "TPASS": attempt.count("TPASS"),
            "TFAIL": attempt.count("TFAIL"),
            "TBROK": attempt.count("TBROK"),
            "TCONF": attempt.count("TCONF"),
            "TWARN": attempt.count("TWARN"),
        },
        "log": attempt.log,
        "start": attempt.start,
        "end": attempt.end,
        "failures": failures,
        "errors": attempt.errors,
    })
}

pub fn render_attempt_details(directory: &Path, attempt: &Attempt) -> String {
    let outcome = attempt.outcome();
    if !needs_details(outcome) {
        return String::new();
    }
    let preview = failure_preview(directory, attempt, FAILURE_ASSERTION_LIMIT);
    let mut out = String::new();
    if preview.lines.is_empty() {
        let path = directory.join(&attempt.log);
        match fs::read(&path) {
            Err(error) => {
                let _ = writeln!(out, "    原始日志不可读 {}: {error}", path.display());
            }
            Ok(_) => {
                let _ = writeln!(
                    out,
                    "    未记录 TFAIL/TBROK/TWARN 失败断言（{}）",
                    log_location(attempt)
                );
            }
        }
    } else {
        for item in &preview.lines {
            match (&item.text, &item.error) {
                (Some(text), _) => {
                    let _ = writeln!(
                        out,
                        "    {} {}:{}: {}",
                        item.kind, item.log, item.line, text
                    );
                }
                (None, Some(error)) => {
                    let _ = writeln!(
                        out,
                        "    {} {}:{}: 无法读取断言原文（{error}）",
                        item.kind, item.log, item.line
                    );
                }
                (None, None) => {
                    let _ = writeln!(
                        out,
                        "    {} {}:{}: 无法读取断言原文",
                        item.kind, item.log, item.line
                    );
                }
            }
        }
        if preview.total > preview.lines.len() {
            let _ = writeln!(
                out,
                "    另有 {} 条失败或告警断言未展开",
                preview.total - preview.lines.len()
            );
        }
    }
    for error in &attempt.errors {
        let _ = writeln!(out, "    错误：{error}");
    }
    out
}

pub fn render_attempts(directory: &Path, attempts: &[Attempt]) -> String {
    let mut sorted: Vec<&Attempt> = attempts.iter().collect();
    sorted.sort_by_key(|attempt| {
        (
            attempt.arch.clone(),
            attempt.libc != "musl",
            attempt.ordinal,
            attempt.name.clone(),
        )
    });
    let mut out = String::new();
    for attempt in sorted {
        let _ = writeln!(out, "  {}", attempt_summary(attempt));
        out.push_str(&render_attempt_details(directory, attempt));
    }
    out
}

pub fn render_run_header(run: &Run) -> String {
    format!(
        "运行 {}（{}） · {} · 源码 {} · 证据目录 {}",
        run.id,
        run.mode,
        completion_text(run.complete),
        run.revision.as_deref().unwrap_or("未知"),
        run.directory
    )
}

pub fn render_run(run: &Run) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}", render_run_header(run));
    if let Some(groups) = run.summary["ltp"].as_object() {
        for (libc, group) in groups {
            if let (Some(expected), Some(started), Some(statuses)) = (
                group["expected"].as_u64(),
                group["started"].as_u64(),
                group["statuses"].as_u64(),
            ) {
                let _ = writeln!(
                    out,
                    "  ltp-{libc}：预期 {expected} 项，已启动 {started} 项，已取得状态 {statuses} \
                     项，未完成 {} 项，未启动 {} 项",
                    started.saturating_sub(statuses),
                    expected.saturating_sub(started)
                );
            }
        }
    }
    for error in &run.errors {
        let _ = writeln!(out, "  问题：{error}");
    }
    let attempts = render_attempts(Path::new(&run.directory), &run.attempts);
    if attempts.is_empty() {
        let _ = writeln!(out, "  没有可展示的用例尝试");
    } else {
        out.push_str(&attempts);
    }
    out
}

fn has_non_test_error(run: &Run) -> bool {
    let mut classified = run.test_diagnostics.clone();
    for error in &run.errors {
        if let Some(index) = classified.iter().position(|item| item == error) {
            classified.remove(index);
        } else {
            return true;
        }
    }
    false
}

/// Typed exit classification for one completed execution directory.
///
/// `Success`: execution complete and every case is passing/skipped/partial_skip.
/// `TestFailure`: execution complete, but test outcomes include failure/timeout/
/// warning/no_assertions/cleanup_unknown/conflict.
/// `InfrastructureFailure`: incomplete execution, evidence/manifest errors,
/// source conflict or any non-attempt diagnostic error.
pub fn run_exit_status(run: &Run) -> ExitStatus {
    let class = if run.complete != Some(true) || has_non_test_error(run) {
        ExitClass::InfrastructureFailure
    } else {
        let mut incomplete = false;
        let mut test_failure = false;
        for attempt in &run.attempts {
            let outcome = attempt.outcome();
            if outcome_is_success(outcome) {
                continue;
            }
            if outcome_is_test_failure(outcome) {
                test_failure = true;
            } else {
                incomplete = true;
            }
        }
        if incomplete {
            ExitClass::InfrastructureFailure
        } else if test_failure {
            ExitClass::TestFailure
        } else if !run.errors.is_empty() || !run.test_diagnostics.is_empty() {
            // A parse/session diagnostic without any non-passing attempt is not a
            // usable passing result.
            ExitClass::InfrastructureFailure
        } else {
            ExitClass::Success
        }
    };
    ExitStatus::new(class, class.run_exit_code())
}

pub fn run_exit_code(run: &Run) -> u8 {
    run_exit_status(run).code
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn failure_preview_reads_original_lines_strips_ansi_and_crlf_and_limits() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("rv.log"),
            b"RUN LTP CASE bad\r\n\
              \x1b[1;31mbad.c:42: TFAIL: bad failed\x1b[0m\r\n\
              \x1b[33mbad.c:43: TBROK: broke\x1b[0m\r\n\
              bad.c:44: TFAIL: extra1\r\n\
              bad.c:45: TFAIL: extra2\r\n\
              bad.c:46: TFAIL: extra3\r\n\
              bad.c:47: TFAIL: extra4\r\n",
        )
        .unwrap();
        let attempt = Attempt {
            arch: "rv".into(),
            libc: "musl".into(),
            name: "bad".into(),
            log: "rv.log".into(),
            start: Some(1),
            end: Some(8),
            exit: Some(33),
            cleaned: Some(true),
            assertions: BTreeMap::from([
                ("TFAIL".into(), vec![2, 4, 5, 6, 7]),
                ("TBROK".into(), vec![3]),
            ]),
            ..Default::default()
        };
        let preview = failure_preview(dir.path(), &attempt, 5);
        assert_eq!(preview.total, 6);
        assert_eq!(preview.lines.len(), 5);
        assert_eq!(preview.lines[0].kind, "TFAIL");
        assert_eq!(
            preview.lines[0].text.as_deref(),
            Some("bad.c:42: TFAIL: bad failed")
        );
        assert_eq!(
            preview.lines[1].text.as_deref(),
            Some("bad.c:43: TBROK: broke")
        );
        assert!(
            preview
                .lines
                .iter()
                .all(|line| !line.text.as_deref().unwrap().contains('\x1b')
                    && !line.text.as_deref().unwrap().contains('\r'))
        );
        let limited = failure_preview(dir.path(), &attempt, 1);
        assert_eq!(limited.total, 6);
        assert_eq!(limited.lines.len(), 1);
        let details = render_attempt_details(dir.path(), &attempt);
        assert!(details.contains("TFAIL rv.log:2: bad.c:42: TFAIL: bad failed"));
        assert!(details.contains("另有 1 条失败或告警断言未展开"));

        let all = failure_assertions(dir.path(), &attempt);
        assert_eq!(all.len(), 6);
        assert_eq!(all[5].text.as_deref(), Some("bad.c:47: TFAIL: extra4"));
        let record = case_record(dir.path(), &attempt);
        assert_eq!(record["assertions"]["TFAIL"], 5);
        assert_eq!(record["assertions"]["TBROK"], 1);
        assert_eq!(record["failures"].as_array().unwrap().len(), 6);
        assert_eq!(record["failures"][0]["kind"], "TFAIL");
        assert_eq!(record["failures"][0]["line"], 2);
        assert_eq!(record["failures"][0]["text"], "bad.c:42: TFAIL: bad failed");
    }

    #[test]
    fn failure_preview_explains_unreadable_log_and_missing_line() {
        let dir = tempdir().unwrap();
        let attempt = Attempt {
            arch: "rv".into(),
            libc: "musl".into(),
            name: "bad".into(),
            log: "rv.log".into(),
            start: Some(1),
            end: Some(2),
            exit: Some(1),
            cleaned: Some(true),
            assertions: BTreeMap::from([("TFAIL".into(), vec![2])]),
            ..Default::default()
        };
        let missing = failure_preview(dir.path(), &attempt, 5);
        assert!(
            missing.lines[0]
                .error
                .as_deref()
                .is_some_and(|error| error.contains("无法读取原始日志"))
        );
        let details = render_attempt_details(dir.path(), &attempt);
        assert!(details.contains("无法读取断言原文"), "{details}");
        assert!(details.contains("rv.log:2"), "{details}");

        fs::write(dir.path().join("rv.log"), b"only line\n").unwrap();
        let out_of_range = failure_preview(dir.path(), &attempt, 5);
        assert!(
            out_of_range.lines[0]
                .error
                .as_deref()
                .is_some_and(|error| error.contains("第 2 行不存在"))
        );
    }

    fn run(complete: Option<bool>, attempt: Attempt, errors: Vec<String>) -> Run {
        Run {
            id: "run-id".into(),
            mode: "runner".into(),
            revision: Some("rev".into()),
            directory: "/tmp/evidence".into(),
            complete,
            errors,
            manifest: serde_json::json!({"arch": "rv"}),
            attempts: vec![attempt],
            ..Default::default()
        }
    }

    fn passing() -> Attempt {
        Attempt {
            arch: "rv".into(),
            libc: "musl".into(),
            name: "ok".into(),
            ordinal: 1,
            log: "rv.log".into(),
            start: Some(1),
            end: Some(3),
            exit: Some(0),
            cleaned: Some(true),
            assertions: BTreeMap::from([("TPASS".into(), vec![2])]),
            ..Default::default()
        }
    }

    #[test]
    fn run_exit_code_classifies_complete_test_failure_and_incomplete() {
        let success = run_exit_status(&run(Some(true), passing(), vec![]));
        assert_eq!(success.class, ExitClass::Success);
        assert_eq!(success.code, 0);
        assert_eq!(run_exit_code(&run(Some(true), passing(), vec![])), 0);

        let skipped = Attempt {
            exit: Some(32),
            assertions: BTreeMap::from([("TCONF".into(), vec![2])]),
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), skipped, vec![])), 0);
        let partial = Attempt {
            exit: Some(0),
            assertions: BTreeMap::from([("TPASS".into(), vec![2]), ("TCONF".into(), vec![3])]),
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), partial, vec![])), 0);

        let failed = Attempt {
            exit: Some(33),
            assertions: BTreeMap::from([("TFAIL".into(), vec![2])]),
            ..passing()
        };
        let test_failure = run_exit_status(&run(Some(true), failed.clone(), vec![]));
        assert_eq!(test_failure.class, ExitClass::TestFailure);
        assert_eq!(test_failure.code, 2);
        assert_eq!(run_exit_code(&run(Some(true), failed.clone(), vec![])), 2);
        let timeout = Attempt {
            timeout: true,
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), timeout.clone(), vec![])), 2);
        let warning = Attempt {
            assertions: BTreeMap::from([("TPASS".into(), vec![2]), ("TWARN".into(), vec![3])]),
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), warning, vec![])), 2);
        let no_assertions = Attempt {
            assertions: BTreeMap::new(),
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), no_assertions, vec![])), 2);
        let cleanup_unknown = Attempt {
            cleaned: None,
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), cleanup_unknown, vec![])), 2);
        let conflict = Attempt {
            errors: vec!["ambiguous boundary".into()],
            ..passing()
        };
        assert_eq!(run_exit_code(&run(Some(true), conflict, vec![])), 2);

        for incomplete in [
            run(Some(false), passing(), vec![]),
            run(None, passing(), vec![]),
        ] {
            let status = run_exit_status(&incomplete);
            assert_eq!(status.class, ExitClass::InfrastructureFailure);
            assert_eq!(status.code, 1);
        }
        assert_eq!(run_exit_code(&run(Some(false), passing(), vec![])), 1);
        assert_eq!(run_exit_code(&run(None, passing(), vec![])), 1);
        assert_eq!(
            run_exit_code(&run(Some(true), passing(), vec!["missing rv.log".into()])),
            1
        );
        assert_eq!(
            run_exit_code(&run(Some(true), passing(), vec!["source conflict".into()])),
            1
        );
        let mut timeout_complete = run(
            Some(true),
            timeout.clone(),
            vec!["rv.log:2: deadline: TIMEOUT".into()],
        );
        timeout_complete.test_diagnostics = vec!["rv.log:2: deadline: TIMEOUT".into()];
        assert_eq!(run_exit_code(&timeout_complete), 2);
        let mut timeout_incomplete = run(
            Some(false),
            timeout,
            vec!["rv.log:2: deadline: TIMEOUT".into()],
        );
        timeout_incomplete.test_diagnostics = vec!["rv.log:2: deadline: TIMEOUT".into()];
        assert_eq!(run_exit_code(&timeout_incomplete), 1);
        assert_eq!(
            run_exit_code(&run(
                Some(true),
                passing(),
                vec!["rv.log: missing end of ltp-musl".into()]
            )),
            1
        );
        assert_eq!(
            run_exit_code(&run(
                Some(true),
                failed.clone(),
                vec!["rv.log: missing end of ltp-musl".into()]
            )),
            1
        );
        let mut failed_with_deadline = run(
            Some(true),
            failed.clone(),
            vec!["rv.log:2: deadline: TIMEOUT".into()],
        );
        failed_with_deadline.test_diagnostics = vec!["rv.log:2: deadline: TIMEOUT".into()];
        assert_eq!(run_exit_code(&failed_with_deadline), 2);
        assert_eq!(run_exit_code(&run(Some(true), failed, vec![])), 2);
    }

    #[test]
    fn imported_parse_diagnostics_keep_deadline_at_two_and_structural_errors_at_one() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("manifest.json"),
            serde_json::to_vec(&json!({
                "arch": "rv",
                "mode": "full",
                "revision": "f".repeat(40),
                "source_tree": "tree",
                "source_verified": true,
                "runner_sha256": "a".repeat(64),
                "runner_source_sha256": "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3",
                "expected": {"musl": ["A"]},
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            dir.path().join("summary.json"),
            br#"{"mode":"full","complete":true,"errors":[]}"#,
        )
        .unwrap();
        let passing = "#### OS COMP TEST GROUP START ltp-musl ####\n\
                       RUN LTP CASE A\nA.c:1: TPASS: ok\nFAIL LTP CASE A : 0\n\
                       #### OS COMP TEST GROUP END ltp-musl ####\n\
                       #### OS COMP TEST GROUP START unixbench-musl ####\n\
                       #### OS COMP TEST GROUP END unixbench-musl ####\n";
        fs::write(dir.path().join("rv.log"), passing).unwrap();
        let run = crate::import::load(dir.path()).unwrap();
        assert_eq!(run_exit_code(&run), 0);

        let timeout = passing.replace(
            "FAIL LTP CASE A : 0",
            "TIMEOUT LTP CASE A: deadline observed; exit may have raced\nFAIL LTP CASE A : 0",
        );
        fs::write(dir.path().join("rv.log"), timeout).unwrap();
        let timeout_run = crate::import::load(dir.path()).unwrap();
        assert!(
            timeout_run
                .errors
                .iter()
                .any(|error| error.contains("deadline"))
        );
        assert!(
            timeout_run
                .test_diagnostics
                .iter()
                .any(|error| error.contains("deadline"))
        );
        assert_eq!(run_exit_code(&timeout_run), 2);

        fs::write(
            dir.path().join("rv.log"),
            "#### OS COMP TEST GROUP START ltp-musl ####\n\
             RUN LTP CASE A\nA.c:1: TFAIL: bad\nFAIL LTP CASE A : 33\n",
        )
        .unwrap();
        let failed = crate::import::load(dir.path()).unwrap();
        assert!(
            failed
                .errors
                .iter()
                .any(|error| error.contains("missing end"))
        );
        assert!(failed.test_diagnostics.is_empty());
        assert_eq!(run_exit_code(&failed), 1);
    }

    #[test]
    fn report_and_import_commands_quote_explicit_db_path() {
        assert_eq!(report_command("abc", None), "xtest report abc");
        assert_eq!(
            report_command("abc", Some(Path::new("/tmp/opencode/db.sqlite3"))),
            "xtest --db /tmp/opencode/db.sqlite3 report abc"
        );
        assert_eq!(
            report_command("abc", Some(Path::new("/tmp/with space/db.sqlite3"))),
            "xtest --db '/tmp/with space/db.sqlite3' report abc"
        );
        assert_eq!(
            import_command(Path::new("/tmp/campaign one"), Some(Path::new("custom.db"))),
            "xtest --db custom.db import '/tmp/campaign one'"
        );
    }

    #[test]
    fn render_run_uses_natural_language_and_includes_failure_origin() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("rv.log"),
            b"RUN LTP CASE bad\nbad.c:42: TFAIL: bad failed\n",
        )
        .unwrap();
        let failed = Attempt {
            arch: "rv".into(),
            libc: "musl".into(),
            name: "bad".into(),
            ordinal: 1,
            log: "rv.log".into(),
            start: Some(1),
            end: Some(3),
            exit: Some(33),
            assertions: BTreeMap::from([("TFAIL".into(), vec![2])]),
            ..Default::default()
        };
        let mut value = run(Some(true), failed, vec![]);
        value.directory = dir.path().display().to_string();
        value.summary = serde_json::json!({
            "ltp": {"musl": {"expected": 1, "started": 1, "statuses": 1}}
        });
        let text = render_run(&value);
        assert!(text.contains("测试完成（执行覆盖完整）"), "{text}");
        assert!(text.contains("ltp-musl：预期 1 项"), "{text}");
        assert!(text.contains("失败"), "{text}");
        assert!(
            text.contains("TPASS=0 TFAIL=1 TBROK=0 TCONF=0 TWARN=0"),
            "{text}"
        );
        assert!(text.contains("exit=33"), "{text}");
        assert!(text.contains("rv.log:1-3"), "{text}");
        assert!(
            text.contains("TFAIL rv.log:2: bad.c:42: TFAIL: bad failed"),
            "{text}"
        );
        assert!(!text.contains("complete=True"), "{text}");
        assert!(!text.contains("complete=true"), "{text}");
    }
}
