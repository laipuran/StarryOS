use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    sync::LazyLock,
};

use anyhow::Result;
use regex::Regex;
use serde_json::{Map, Value, json};

use crate::model::{Attempt, Run};

const VARIANTS: [&str; 2] = ["baseline", "target"];
const ARCHES: [&str; 2] = ["rv", "la"];
const LIBCS: [&str; 2] = ["musl", "glibc"];
const CHECK_NAMES: [&str; 13] = [
    "isolated_timing",
    "matched_build_inputs",
    "snapshot",
    "loaded_elf",
    "embedded_manifest",
    "full_prefix_and_disk_order",
    "unique_status",
    "strict_additions",
    "cleanup",
    "existing_coverage_and_assertions",
    "following_groups",
    "total_and_ltp_time",
    "confirmed_budget_margin",
];
const FOLLOWING_GROUPS: [(&str, &str); 12] = [
    ("START", "ltp-musl"),
    ("END", "ltp-musl"),
    ("START", "ltp-glibc"),
    ("END", "ltp-glibc"),
    ("START", "lmbench-musl"),
    ("END", "lmbench-musl"),
    ("START", "lmbench-glibc"),
    ("END", "lmbench-glibc"),
    ("START", "unixbench-musl"),
    ("END", "unixbench-musl"),
    ("START", "unixbench-glibc"),
    ("END", "unixbench-glibc"),
];

static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]").unwrap());
static LTP_REQUESTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^LTP profile: contest \((\d+) requested\)$").unwrap());
static LTP_EXECUTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^LTP profile: contest \((\d+) executed, (\d+) requested\)$").unwrap()
});
static GROUP_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#### OS COMP TEST GROUP (START|END) (\S+) ####$").unwrap());
static UNIXBENCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Unixbench .+ test\([^)]+\):\s*[0-9]+(?:\.[0-9]+)?$").unwrap());

pub struct ComparisonInput {
    pub plan_id: String,
    pub plan: Value,
    pub baseline_manifest: Vec<String>,
    pub target_manifest: Vec<String>,
    pub runs: BTreeMap<(String, String), Run>,
    pub order: Vec<(String, String)>,
    pub budget: Option<Value>,
    pub budget_trusted: bool,
}

fn key(variant: &str, arch: &str) -> (String, String) {
    (variant.to_owned(), arch.to_owned())
}

fn check(passed: bool, details: Vec<Value>) -> (bool, Vec<Value>) {
    (passed, details)
}

fn is_hex64_str(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_hex64(value: &Value) -> bool {
    value.as_str().is_some_and(is_hex64_str)
}

fn artifact_conflicts_empty(manifest: &Value) -> bool {
    match manifest.get("artifact_conflicts") {
        None | Some(Value::Null) => true,
        Some(Value::Array(items)) => items.is_empty(),
        Some(_) => false,
    }
}

fn errors_empty(errors: Option<&Value>) -> bool {
    match errors {
        None | Some(Value::Null) => true,
        Some(Value::Array(items)) => items.is_empty(),
        Some(_) => false,
    }
}

fn present_value(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(s) => !s.is_empty() && s != "unknown",
        Value::Number(_) | Value::Bool(_) => true,
        Value::Array(_) | Value::Object(_) => !value.is_null(),
    }
}

fn number(value: Option<f64>) -> Value {
    value
        .filter(|v| v.is_finite())
        .map_or(Value::Null, |v| json!(v))
}

fn clean_text(raw: &[u8]) -> String {
    ANSI.replace_all(&String::from_utf8_lossy(raw), "")
        .into_owned()
}

fn read_clean_log(run: &Run, arch: &str) -> std::result::Result<String, String> {
    let path = Path::new(&run.directory).join(format!("{arch}.log"));
    let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(clean_text(&bytes))
}

#[derive(Clone, Default)]
struct Timeline {
    total_s: Option<f64>,
    ltp_s: Option<f64>,
    errors: Vec<String>,
}

fn read_timeline(run: &Run, arch: &str) -> Timeline {
    let path = Path::new(&run.directory).join(format!("{arch}-timeline.log"));
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Timeline {
                errors: vec![format!("cannot read {}: {error}", path.display())],
                ..Timeline::default()
            };
        }
    };
    let text = clean_text(&bytes);
    let mut total_s = None;
    let mut first_ltp_start = None;
    let mut last_ltp_end = None;
    let mut errors = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, |c: char| c.is_whitespace());
        let Some(token) = parts.next() else {
            continue;
        };
        let Ok(timestamp) = token.parse::<f64>() else {
            continue;
        };
        if !timestamp.is_finite() {
            errors.push(format!("non-finite timeline timestamp {token:?}"));
            total_s = None;
            continue;
        }
        total_s = Some(timestamp);
        let message = parts.next().unwrap_or_default().trim_start();
        if message.contains("TEST GROUP START ltp-") && first_ltp_start.is_none() {
            first_ltp_start = Some(timestamp);
        }
        if message.contains("TEST GROUP END ltp-") {
            last_ltp_end = Some(timestamp);
        }
    }
    if total_s.is_none() {
        errors.push("no finite timeline timestamp".into());
    }
    let ltp_s = match (first_ltp_start, last_ltp_end) {
        (Some(start), Some(end)) => {
            let delta = end - start;
            if delta.is_finite() {
                Some(delta)
            } else {
                errors.push("non-finite ltp duration".into());
                None
            }
        }
        _ => {
            errors.push("missing LTP group start/end timeline timestamp".into());
            None
        }
    };
    Timeline {
        total_s,
        ltp_s,
        errors,
    }
}

struct Binding {
    commit: Option<String>,
    tree: Option<String>,
    baseline_sha256: Option<String>,
    target_sha256: Option<String>,
    cases: Vec<String>,
    errors: Vec<String>,
}

fn parse_binding(input: &ComparisonInput) -> Binding {
    let plan = &input.plan;
    let mut errors = Vec::new();
    if !plan.is_object() {
        errors.push("plan is not an object".into());
    }
    let mut text_field = |name: &str| {
        let value = plan
            .get(name)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());
        if value.is_none() {
            errors.push(format!("plan.{name} missing or empty"));
        }
        value.map(str::to_owned)
    };
    let commit = text_field("commit");
    let tree = text_field("tree");
    let baseline_sha256 = text_field("baseline_sha256");
    let target_sha256 = text_field("target_sha256");
    if let Some(sha) = &baseline_sha256
        && !is_hex64_str(sha)
    {
        errors.push("plan.baseline_sha256 is not a 64-digit hex digest".into());
    }
    if let Some(sha) = &target_sha256
        && !is_hex64_str(sha)
    {
        errors.push("plan.target_sha256 is not a 64-digit hex digest".into());
    }
    if let Some(profile) = plan.get("profile")
        && profile.as_str() != Some("contest")
    {
        errors.push("plan.profile is not contest".into());
    }
    for (name, list) in [
        ("baseline_count", &input.baseline_manifest),
        ("target_count", &input.target_manifest),
    ] {
        match plan.get(name).and_then(Value::as_u64) {
            Some(count) if count as usize == list.len() => {}
            Some(count) => errors.push(format!(
                "plan.{name}={count} does not match list length {}",
                list.len()
            )),
            None => errors.push(format!("plan.{name} missing or not an unsigned integer")),
        }
    }
    let cases = match plan.get("cases").and_then(Value::as_array) {
        Some(values) => {
            let mut names = Vec::new();
            for (index, value) in values.iter().enumerate() {
                match value.as_str().filter(|s| !s.is_empty()) {
                    Some(name) => names.push(name.to_owned()),
                    None => errors.push(format!("plan.cases[{index}] is not a non-empty string")),
                }
            }
            names
        }
        None => {
            errors.push("plan.cases missing or not an array".into());
            Vec::new()
        }
    };
    if cases.windows(2).any(|pair| pair[0] >= pair[1]) {
        errors.push("plan.cases is not strictly sorted and unique".into());
    }
    for (name, list) in [
        ("baseline_manifest", &input.baseline_manifest),
        ("target_manifest", &input.target_manifest),
    ] {
        if list.iter().any(String::is_empty) {
            errors.push(format!("{name} contains an empty case name"));
        }
        if list.windows(2).any(|pair| pair[0] >= pair[1]) {
            errors.push(format!("{name} is not strictly sorted and unique"));
        }
    }
    let baseline_set: BTreeSet<&str> = input.baseline_manifest.iter().map(String::as_str).collect();
    if cases
        .iter()
        .any(|name| baseline_set.contains(name.as_str()))
    {
        errors.push("plan.cases overlaps baseline_manifest".into());
    }
    let mut union: BTreeSet<String> = input.baseline_manifest.iter().cloned().collect();
    union.extend(cases.iter().cloned());
    let union: Vec<String> = union.into_iter().collect();
    if union != input.target_manifest {
        errors.push(
            "target_manifest is not the sorted union of baseline_manifest and plan.cases".into(),
        );
    }
    Binding {
        commit,
        tree,
        baseline_sha256,
        target_sha256,
        cases,
        errors,
    }
}

fn evaluate_isolated_timing(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut details = Vec::new();
    let mut ok = true;
    if input.order != crate::contest::SERIAL_ORDER.map(|(variant, arch)| key(variant, arch)) {
        ok = false;
        details.push(json!("unexpected serial execution order"));
    }
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            match input.runs.get(&k) {
                None => {
                    ok = false;
                    details.push(json!(format!("missing run {variant}/{arch}")));
                }
                Some(run) => {
                    if run.manifest.get("timing_exclusive") != Some(&Value::Bool(true)) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch} manifest.timing_exclusive is not true"
                        )));
                    }
                }
            }
        }
    }
    check(ok, details)
}

fn collect_consistency(
    input: &ComparisonInput,
    details: &mut Vec<Value>,
    ok: &mut bool,
    label: &str,
    getter: impl Fn(&Run) -> Option<Value>,
) {
    let mut values = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                *ok = false;
                details.push(json!(format!("{label}: missing run {variant}/{arch}")));
                continue;
            };
            match getter(run) {
                Some(value) if present_value(&value) => {
                    values.push((format!("{variant}/{arch}"), value));
                }
                Some(_) => {
                    *ok = false;
                    details.push(json!(format!(
                        "{label}: {variant}/{arch} value is null or unknown"
                    )));
                }
                None => {
                    *ok = false;
                    details.push(json!(format!("{label}: {variant}/{arch} is missing")));
                }
            }
        }
    }
    if values.len() == 4
        && values
            .iter()
            .skip(1)
            .any(|(_, value)| value != &values[0].1)
    {
        *ok = false;
        let rendered = values
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join(", ");
        details.push(json!(format!("{label} differs across runs: {rendered}")));
    }
}

fn evaluate_matched_build_inputs(input: &ComparisonInput, binding: &Binding) -> (bool, Vec<Value>) {
    let mut ok = binding.errors.is_empty();
    let mut details: Vec<Value> = binding.errors.iter().map(|error| json!(error)).collect();
    let commit = binding.commit.as_deref();
    let tree = binding.tree.as_deref();
    let base_sha = binding.baseline_sha256.as_deref();
    let target_sha = binding.target_sha256.as_deref();
    let plan_environment = input
        .plan
        .get("environment")
        .filter(|value| value.is_object());
    if plan_environment.is_none() {
        ok = false;
        details.push(json!("plan.environment missing or not an object"));
    }
    if plan_environment
        .and_then(|environment| environment.get("profile"))
        .and_then(Value::as_str)
        != Some("contest")
    {
        ok = false;
        details.push(json!("plan.environment.profile is not contest"));
    }
    let plan_container_image = plan_environment
        .and_then(|environment| environment.get("container_image"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let plan_container_id = plan_environment
        .and_then(|environment| environment.get("container_id"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let plan_toolchain = plan_environment
        .and_then(|environment| environment.get("toolchain"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    if plan_container_image.is_none() {
        ok = false;
        details.push(json!("plan.environment.container_image missing or empty"));
    }
    if plan_container_id.is_none() {
        ok = false;
        details.push(json!("plan.environment.container_id missing or empty"));
    }
    if plan_toolchain.is_none() {
        ok = false;
        details.push(json!("plan.environment.toolchain missing or empty"));
    }
    let plan_disks = plan_environment
        .and_then(|environment| environment.get("test_disks"))
        .filter(|value| value.is_object());
    let plan_disk_sha = |arch: &str| -> Option<&str> {
        plan_disks
            .and_then(|disks| disks.get(arch))
            .and_then(Value::as_str)
            .filter(|value| is_hex64_str(value))
    };
    for arch in ARCHES {
        if plan_disk_sha(arch).is_none() {
            ok = false;
            details.push(json!(format!(
                "plan.environment.test_disks.{arch} missing or not a 64-digit hex digest"
            )));
        }
    }
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            let manifest = &run.manifest;
            match (
                manifest.get("container").and_then(Value::as_str),
                plan_container_image,
            ) {
                (Some(actual), Some(expected)) if actual == expected => {}
                (actual, expected) => {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.container {actual:?} != plan {expected:?}"
                    )));
                }
            }
            match (
                manifest.get("container_id").and_then(Value::as_str),
                plan_container_id,
            ) {
                (Some(actual), Some(expected)) if actual == expected => {}
                (actual, expected) => {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.container_id {actual:?} != plan {expected:?}"
                    )));
                }
            }
            if let Some(expected) = plan_toolchain {
                let build_toolchain = manifest
                    .get("build_environment")
                    .and_then(|environment| environment.get("RUSTUP_TOOLCHAIN"))
                    .and_then(Value::as_str);
                let run_toolchain = manifest
                    .get("environment")
                    .and_then(|environment| environment.get("RUSTUP_TOOLCHAIN"))
                    .and_then(Value::as_str);
                if build_toolchain != Some(expected) || run_toolchain != Some(expected) {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} RUSTUP_TOOLCHAIN build={build_toolchain:?} \
                         environment={run_toolchain:?} != plan {expected:?}"
                    )));
                }
            }
            match (
                manifest.get("image_sha256").and_then(Value::as_str),
                plan_disk_sha(arch),
            ) {
                (Some(actual), Some(expected)) if actual == expected => {}
                (actual, expected) => {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.image_sha256 {actual:?} != plan test disk \
                         {expected:?}"
                    )));
                }
            }
            if !run.source_verified
                || manifest.get("source_verified").and_then(Value::as_bool) == Some(false)
            {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} source_verified is not true"
                )));
            }
            if manifest.get("source_conflict").and_then(Value::as_bool) == Some(true) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} manifest.source_conflict is true"
                )));
            }
            if !run.errors.is_empty() {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} run.errors is not empty: {:?}",
                    run.errors
                )));
            }
            if !artifact_conflicts_empty(manifest) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} manifest.artifact_conflicts is not empty"
                )));
            }
            if let Some(commit) = commit {
                if run.revision.as_deref() != Some(commit) {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} revision {:?} != plan.commit {commit}",
                        run.revision
                    )));
                }
                if let Some(recorded) = manifest.get("revision")
                    && recorded.as_str() != Some(commit)
                {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.revision {:?} != plan.commit {commit}",
                        recorded
                    )));
                }
            }
            if run.mode != "full" {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} mode {:?} != full",
                    run.mode
                )));
            }
            if let Some(mode) = manifest.get("mode")
                && mode.as_str() != Some("full")
            {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} manifest.mode {mode} != full"
                )));
            }
            if manifest.get("profile").and_then(Value::as_str) != Some("contest") {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} manifest.profile is not contest"
                )));
            }
            let plan_sha = if variant == "baseline" {
                base_sha
            } else {
                target_sha
            };
            match (
                manifest
                    .get("contest_manifest_sha256")
                    .and_then(Value::as_str),
                plan_sha,
            ) {
                (Some(actual), Some(expected)) if actual == expected => {}
                (actual, expected) => {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} contest_manifest_sha256 {:?} != plan {:?}",
                        actual, expected
                    )));
                }
            }
            if variant == "baseline" {
                match (run.tree.as_deref(), tree) {
                    (Some(actual), Some(expected)) if actual == expected => {}
                    (actual, expected) => {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch} source_tree {:?} != plan.tree {:?}",
                            actual, expected
                        )));
                    }
                }
            }
            let expected_list = if variant == "baseline" {
                &input.baseline_manifest
            } else {
                &input.target_manifest
            };
            for libc in LIBCS {
                let matches = manifest
                    .get("expected")
                    .and_then(|expected| expected.get(libc))
                    .and_then(Value::as_array)
                    .is_some_and(|values| {
                        values.len() == expected_list.len()
                            && values
                                .iter()
                                .zip(expected_list)
                                .all(|(value, name)| value.as_str() == Some(name.as_str()))
                    });
                if !matches {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.expected.{libc} != {variant}_manifest"
                    )));
                }
            }
        }
    }
    for field in ["MEM", "SMP", "SNAPSHOT"] {
        collect_consistency(
            input,
            &mut details,
            &mut ok,
            &format!("environment.{field}"),
            |run| {
                run.manifest
                    .get("environment")
                    .and_then(|env| env.get(field))
                    .cloned()
            },
        );
    }
    for field in ["LTP_PROFILE", "RUSTUP_TOOLCHAIN"] {
        collect_consistency(
            input,
            &mut details,
            &mut ok,
            &format!("build_environment.{field}"),
            |run| {
                run.manifest
                    .get("build_environment")
                    .and_then(|env| env.get(field))
                    .cloned()
            },
        );
    }
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                continue;
            };
            if run.manifest["build_environment"]["LTP_PROFILE"].as_str() != Some("contest") {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} build_environment.LTP_PROFILE is not contest"
                )));
            }
        }
    }
    collect_consistency(input, &mut details, &mut ok, "revision", |run| {
        run.revision.clone().map(Value::String)
    });
    for arch in ARCHES {
        for field in ["container_id", "image_sha256"] {
            let mut values = Vec::new();
            for variant in VARIANTS {
                let k = key(variant, arch);
                let Some(run) = input.runs.get(&k) else {
                    ok = false;
                    details.push(json!(format!("{field}: missing run {variant}/{arch}")));
                    continue;
                };
                match run
                    .manifest
                    .get(field)
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                {
                    Some(value) => values.push((variant, value)),
                    None => {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch} manifest.{field} missing or empty"
                        )));
                    }
                }
            }
            if values.len() == 2 && values[0].1 != values[1].1 {
                ok = false;
                details.push(json!(format!(
                    "{arch} {field} differs between baseline ({}) and target ({})",
                    values[0].1, values[1].1
                )));
            }
        }
    }
    check(ok, details)
}

fn evaluate_snapshot(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            if run.manifest["environment"]["SNAPSHOT"].as_str() != Some("y") {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} environment.SNAPSHOT is {:?}",
                    run.manifest["environment"]["SNAPSHOT"]
                )));
            }
            if run.manifest.get("launch_check").and_then(Value::as_str) != Some("passed") {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} launch_check is {:?}",
                    run.manifest.get("launch_check")
                )));
            }
            let snapshot_arg = run
                .manifest
                .get("qemu_command")
                .and_then(Value::as_array)
                .is_some_and(|args| args.iter().any(|arg| arg.as_str() == Some("-snapshot")));
            if !snapshot_arg {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} qemu_command is missing -snapshot"
                )));
            }
        }
    }
    check(ok, details)
}

fn evaluate_loaded_elf(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            let manifest = &run.manifest;
            if !is_hex64(&manifest["elf_sha256"]) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} elf_sha256 is not 64 hex digits: {:?}",
                    manifest.get("elf_sha256")
                )));
            }
            if !artifact_conflicts_empty(manifest) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} artifact_conflicts is not empty"
                )));
            }
            if run.summary.get("complete") != Some(&Value::Bool(true)) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} summary.complete is not true"
                )));
            }
            if !errors_empty(run.summary.get("errors")) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} summary.errors is not empty: {:?}",
                    run.summary.get("errors")
                )));
            }
            if !run.errors.is_empty() {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} run.errors is not empty: {:?}",
                    run.errors
                )));
            }
            if !is_hex64(&manifest["runner_sha256"]) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} runner_sha256 is not 64 hex digits: {:?}",
                    manifest.get("runner_sha256")
                )));
            }
        }
    }
    for arch in ARCHES {
        let baseline = input
            .runs
            .get(&key("baseline", arch))
            .and_then(|run| run.manifest.get("runner_sha256"))
            .and_then(Value::as_str);
        let target = input
            .runs
            .get(&key("target", arch))
            .and_then(|run| run.manifest.get("runner_sha256"))
            .and_then(Value::as_str);
        if let (Some(baseline), Some(target)) = (baseline, target)
            && baseline == target
        {
            ok = false;
            details.push(json!(format!(
                "{arch} baseline and target runner_sha256 are identical ({baseline}); manifest \
                 may not be re-embedded"
            )));
        }
    }
    check(ok, details)
}

fn evaluate_embedded_manifest(input: &ComparisonInput, binding: &Binding) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            let manifest = &run.manifest;
            if manifest.get("profile").and_then(Value::as_str) != Some("contest") {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} manifest.profile is not contest"
                )));
            }
            let plan_sha = if variant == "baseline" {
                binding.baseline_sha256.as_deref()
            } else {
                binding.target_sha256.as_deref()
            };
            match (
                manifest
                    .get("contest_manifest_sha256")
                    .and_then(Value::as_str),
                plan_sha,
            ) {
                (Some(actual), Some(expected)) if actual == expected => {}
                (actual, expected) => {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} contest_manifest_sha256 {:?} != plan {:?}",
                        actual, expected
                    )));
                }
            }
            let expected_list = if variant == "baseline" {
                &input.baseline_manifest
            } else {
                &input.target_manifest
            };
            for libc in LIBCS {
                let matches = manifest
                    .get("expected")
                    .and_then(|expected| expected.get(libc))
                    .and_then(Value::as_array)
                    .is_some_and(|values| {
                        values.len() == expected_list.len()
                            && values
                                .iter()
                                .zip(expected_list)
                                .all(|(value, name)| value.as_str() == Some(name.as_str()))
                    });
                if !matches {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.expected.{libc} != {variant}_manifest"
                    )));
                }
            }
            let log = match read_clean_log(run, arch) {
                Ok(log) => log,
                Err(error) => {
                    ok = false;
                    details.push(json!(format!("{variant}/{arch} cannot read log: {error}")));
                    continue;
                }
            };
            let expected_count = expected_list.len() as u64;
            let mut requested = Vec::new();
            let mut executed = Vec::new();
            for line in log.lines() {
                let line = line.trim();
                if let Some(captures) = LTP_REQUESTED.captures(line)
                    && let Ok(value) = captures[1].parse::<u64>()
                {
                    requested.push(value);
                }
                if let Some(captures) = LTP_EXECUTED.captures(line)
                    && let (Ok(ran), Ok(req)) =
                        (captures[1].parse::<u64>(), captures[2].parse::<u64>())
                {
                    executed.push((ran, req));
                }
            }
            if requested.is_empty() {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} log is missing `LTP profile: contest (<N> requested)`"
                )));
            } else if requested.iter().any(|count| *count != expected_count) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} log requested counts {requested:?} != manifest length \
                     {expected_count}"
                )));
            }
            if executed.is_empty() {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} log is missing `LTP profile: contest (<ran> executed, <N> \
                     requested)`"
                )));
            } else {
                let mut valid = false;
                for (ran, req) in &executed {
                    if *req != expected_count {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch} log executed line requested {req} != manifest \
                             length {expected_count}"
                        )));
                    } else if *ran > *req {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch} log executed {ran} > requested {req}"
                        )));
                    } else {
                        valid = true;
                    }
                }
                if !valid {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} log has no valid executed line"
                    )));
                }
            }
        }
    }
    check(ok, details)
}

fn manifest_expected_list(run: &Run, libc: &str) -> Option<Vec<String>> {
    run.manifest
        .get("expected")
        .and_then(|expected| expected.get(libc))
        .and_then(Value::as_array)
        .and_then(|values| {
            values
                .iter()
                .map(|value| value.as_str().map(str::to_owned))
                .collect()
        })
}

fn evaluate_full_prefix_and_disk_order(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            if run.mode != "full" {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} mode {:?} != full",
                    run.mode
                )));
            }
            if run.summary.get("complete") != Some(&Value::Bool(true)) {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch} summary.complete is not true"
                )));
            }
            for attempt in &run.attempts {
                if !LIBCS.contains(&attempt.libc.as_str()) {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} attempt has invalid libc {:?}",
                        attempt.libc
                    )));
                }
                if attempt.arch != arch {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} attempt {} has arch {:?}",
                        attempt.name, attempt.arch
                    )));
                }
                if !attempt.errors.is_empty() {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} {} {} ordinal {} errors: {:?}",
                        attempt.libc, attempt.name, attempt.ordinal, attempt.errors
                    )));
                }
            }
            let mut starts = BTreeMap::<&str, Vec<usize>>::new();
            for libc in LIBCS {
                let Some(expected) = manifest_expected_list(run, libc) else {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.expected.{libc} missing or invalid"
                    )));
                    continue;
                };
                let mut attempts: Vec<&Attempt> = run
                    .attempts
                    .iter()
                    .filter(|attempt| attempt.libc == libc)
                    .collect();
                attempts.sort_by_key(|attempt| attempt.ordinal);
                if attempts.len() != expected.len() {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch}/{libc}: {} attempts for {} expected positions",
                        attempts.len(),
                        expected.len()
                    )));
                }
                let mut seen_positions = BTreeSet::new();
                let mut previous_start = 0usize;
                let mut libc_starts = Vec::new();
                for attempt in &attempts {
                    if attempt.ordinal == 0 || attempt.ordinal > expected.len() {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: invalid ordinal {} for {} positions",
                            attempt.ordinal,
                            expected.len()
                        )));
                    } else if !seen_positions.insert(attempt.ordinal) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: duplicate ordinal {}",
                            attempt.ordinal
                        )));
                    } else if expected[attempt.ordinal - 1] != attempt.name {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc} ordinal {}: name {:?} != expected {:?}",
                            attempt.ordinal,
                            attempt.name,
                            expected[attempt.ordinal - 1]
                        )));
                    }
                    match (attempt.start, attempt.end) {
                        (Some(start), Some(end)) if start > 0 && end > start => {
                            if start <= previous_start {
                                ok = false;
                                details.push(json!(format!(
                                    "{variant}/{arch}/{libc} ordinal {}: start line {start} is \
                                     not after previous {previous_start}",
                                    attempt.ordinal
                                )));
                            }
                            previous_start = start;
                            libc_starts.push(start);
                        }
                        (start, end) => {
                            ok = false;
                            details.push(json!(format!(
                                "{variant}/{arch}/{libc} ordinal {}: invalid boundaries \
                                 start={start:?} end={end:?}",
                                attempt.ordinal
                            )));
                        }
                    }
                }
                for ordinal in 1..=expected.len() {
                    if !seen_positions.contains(&ordinal) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: missing expected ordinal {ordinal} ({})",
                            expected[ordinal - 1]
                        )));
                    }
                }
                starts.insert(libc, libc_starts);
            }
            if let (Some(musl), Some(glibc)) = (starts.get("musl"), starts.get("glibc"))
                && let (Some(max_musl), Some(min_glibc)) = (musl.iter().max(), glibc.iter().min())
                && max_musl >= min_glibc
            {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch}: glibc start line {min_glibc} precedes/mixes with musl \
                     start line {max_musl}"
                )));
            }
        }
    }
    check(ok, details)
}

fn evaluate_unique_status(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            for libc in LIBCS {
                let Some(expected) = manifest_expected_list(run, libc) else {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} manifest.expected.{libc} missing or invalid"
                    )));
                    continue;
                };
                let mut attempts: Vec<&Attempt> = run
                    .attempts
                    .iter()
                    .filter(|attempt| attempt.libc == libc)
                    .collect();
                attempts.sort_by_key(|attempt| attempt.ordinal);
                if attempts.len() != expected.len() {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch}/{libc}: {} attempts for {} expected positions",
                        attempts.len(),
                        expected.len()
                    )));
                }
                let mut seen_positions = BTreeSet::new();
                for attempt in &attempts {
                    if !attempt.errors.is_empty() {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc} ordinal {}: status errors {:?}",
                            attempt.ordinal, attempt.errors
                        )));
                    }
                    if attempt.ordinal == 0 || attempt.ordinal > expected.len() {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: invalid ordinal {}",
                            attempt.ordinal
                        )));
                    } else if !seen_positions.insert(attempt.ordinal) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: duplicate status position ordinal {}",
                            attempt.ordinal
                        )));
                    } else if expected[attempt.ordinal - 1] != attempt.name {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc} ordinal {}: name {:?} != expected {:?}",
                            attempt.ordinal,
                            attempt.name,
                            expected[attempt.ordinal - 1]
                        )));
                    }
                    if attempt.start.is_none() || attempt.end.is_none() || attempt.exit.is_none() {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc} ordinal {} ({}): missing start/end/exit \
                             ({:?}/{:?}/{:?})",
                            attempt.ordinal, attempt.name, attempt.start, attempt.end, attempt.exit
                        )));
                    }
                }
                for ordinal in 1..=expected.len() {
                    if !seen_positions.contains(&ordinal) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: missing expected position ordinal {ordinal}"
                        )));
                    }
                }
                let stats = &run.summary["ltp"][libc];
                let expected_len = expected.len() as u64;
                for field in ["expected", "started", "statuses"] {
                    let reported = stats.get(field).and_then(Value::as_u64);
                    if reported != Some(expected_len) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: summary.ltp.{libc}.{field}={reported:?}, \
                             expected list length {expected_len}"
                        )));
                    }
                }
                let nonzero = attempts
                    .iter()
                    .filter(|attempt| attempt.exit.is_some_and(|code| code != 0))
                    .count() as u64;
                let timeouts = attempts.iter().filter(|attempt| attempt.timeout).count() as u64;
                for (field, actual) in [("nonzero", nonzero), ("timeouts", timeouts)] {
                    let reported = stats.get(field).and_then(Value::as_u64);
                    if reported != Some(actual) {
                        ok = false;
                        details.push(json!(format!(
                            "{variant}/{arch}/{libc}: summary.ltp.{libc}.{field}={reported:?}, \
                             observed {actual}"
                        )));
                    }
                }
            }
        }
    }
    check(ok, details)
}

fn strictly_passing(attempt: &Attempt) -> bool {
    attempt.outcome() == "passing"
        && attempt.errors.is_empty()
        && attempt.count("TPASS") > 0
        && attempt.count("TFAIL") == 0
        && attempt.count("TBROK") == 0
        && attempt.count("TCONF") == 0
        && attempt.count("TWARN") == 0
        && attempt.exit == Some(0)
        && !attempt.timeout
        && attempt.cleaned == Some(true)
}

fn evaluate_strict_additions(input: &ComparisonInput, binding: &Binding) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    let raw_cases = input.plan.get("cases").and_then(Value::as_array);
    match raw_cases {
        None => {
            ok = false;
            details.push(json!("plan.cases is missing or not an array"));
        }
        Some(values)
            if values
                .iter()
                .any(|value| value.as_str().is_none_or(str::is_empty)) =>
        {
            ok = false;
            details.push(json!("plan.cases contains a non-string or empty case"));
            return check(ok, details);
        }
        _ => {}
    }
    let cases = &binding.cases;
    if cases.is_empty() {
        ok = false;
        details.push(json!("plan.cases is empty"));
    }
    for case in cases {
        for arch in ARCHES {
            let k = key("target", arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("{case}: missing target/{arch} run")));
                continue;
            };
            for libc in LIBCS {
                let matches: Vec<&Attempt> = run
                    .attempts
                    .iter()
                    .filter(|attempt| attempt.libc == libc && attempt.name == *case)
                    .collect();
                if matches.len() != 1 {
                    ok = false;
                    details.push(json!(format!(
                        "{case} target/{arch}/{libc}: expected one attempt, found {}",
                        matches.len()
                    )));
                    continue;
                }
                let attempt = matches[0];
                if !strictly_passing(attempt) {
                    ok = false;
                    details.push(json!(format!(
                        "{case} target/{arch}/{libc}: outcome={} TPASS={} TFAIL={} TBROK={} \
                         TCONF={} TWARN={} exit={:?} timeout={} cleaned={:?} errors={:?}",
                        attempt.outcome(),
                        attempt.count("TPASS"),
                        attempt.count("TFAIL"),
                        attempt.count("TBROK"),
                        attempt.count("TCONF"),
                        attempt.count("TWARN"),
                        attempt.exit,
                        attempt.timeout,
                        attempt.cleaned,
                        attempt.errors,
                    )));
                }
            }
        }
    }
    check(ok, details)
}

fn cleanup_conflict(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "cleanup",
        "boundary",
        "interrupted",
        "ambiguous",
        "overlapping",
    ]
    .iter()
    .any(|keyword| lower.contains(keyword))
}

fn evaluate_cleanup(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            for attempt in &run.attempts {
                if attempt.cleaned != Some(true) {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch} {} {} ordinal {}: cleaned={:?}",
                        attempt.libc, attempt.name, attempt.ordinal, attempt.cleaned
                    )));
                }
                for error in &attempt.errors {
                    if cleanup_conflict(error) {
                        ok = false;
                        details.push(json!(format!("{variant}/{arch} attempt error: {error}")));
                    }
                }
            }
            for error in &run.errors {
                if cleanup_conflict(error) {
                    ok = false;
                    details.push(json!(format!("{variant}/{arch} run error: {error}")));
                }
            }
            for error in run
                .summary
                .get("errors")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if cleanup_conflict(error) {
                    ok = false;
                    details.push(json!(format!("{variant}/{arch} summary error: {error}")));
                }
            }
        }
    }
    check(ok, details)
}

fn outcome_rank(outcome: &str) -> u8 {
    // Stable ordering from better to worse; conflict records contradictory
    // evidence and is placed beyond an ordinary failure.
    match outcome {
        "passing" => 0,
        "warning" => 1,
        "partial_skip" | "skipped" => 2,
        "no_assertions" => 3,
        "cleanup_unknown" => 4,
        "failed" => 5,
        "conflict" => 6,
        "timeout" => 7,
        "not_run" | "incomplete" => 8,
        _ => 9,
    }
}

fn named_attempt<'a>(
    run: &'a Run,
    libc: &str,
    name: &str,
) -> std::result::Result<&'a Attempt, String> {
    let matches: Vec<&Attempt> = run
        .attempts
        .iter()
        .filter(|attempt| attempt.libc == libc && attempt.name == name)
        .collect();
    match matches.as_slice() {
        [attempt] => Ok(attempt),
        [] => Err(format!("{} attempt {libc} {name} missing", run.id)),
        _ => Err(format!(
            "{} attempt {libc} {name} duplicated {} times",
            run.id,
            matches.len()
        )),
    }
}

fn covered(attempt: &Attempt) -> bool {
    attempt.start.is_some() && attempt.exit.is_some()
}

fn evaluate_existing_coverage(input: &ComparisonInput, binding: &Binding) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    let cases: BTreeSet<&str> = binding.cases.iter().map(String::as_str).collect();
    let existing: Vec<&String> = input
        .baseline_manifest
        .iter()
        .filter(|name| !cases.contains(name.as_str()))
        .collect();
    for name in existing {
        for arch in ARCHES {
            let baseline_key = key("baseline", arch);
            let target_key = key("target", arch);
            let Some(baseline_run) = input.runs.get(&baseline_key) else {
                ok = false;
                details.push(json!(format!("{name} {arch}: missing baseline run")));
                continue;
            };
            let Some(target_run) = input.runs.get(&target_key) else {
                ok = false;
                details.push(json!(format!("{name} {arch}: missing target run")));
                continue;
            };
            for libc in LIBCS {
                let baseline = match named_attempt(baseline_run, libc, name) {
                    Ok(attempt) => attempt,
                    Err(error) => {
                        ok = false;
                        details.push(json!(format!(
                            "coverage lost: {name} {arch}/{libc}: baseline {error}"
                        )));
                        continue;
                    }
                };
                let target = match named_attempt(target_run, libc, name) {
                    Ok(attempt) => attempt,
                    Err(error) => {
                        ok = false;
                        details.push(json!(format!(
                            "coverage lost: {name} {arch}/{libc}: target {error}"
                        )));
                        continue;
                    }
                };
                if covered(baseline) && !covered(target) {
                    ok = false;
                    details.push(json!(format!(
                        "coverage lost: {name} {arch}/{libc}: baseline start/exit covered, target \
                         start={:?} exit={:?}",
                        target.start, target.exit
                    )));
                }
                let base_outcome = baseline.outcome();
                let target_outcome = target.outcome();
                if outcome_rank(target_outcome) > outcome_rank(base_outcome) {
                    ok = false;
                    details.push(json!(format!(
                        "outcome regressed: {name} {arch}/{libc}: {base_outcome} -> \
                         {target_outcome} (TPASS {} -> {})",
                        baseline.count("TPASS"),
                        target.count("TPASS")
                    )));
                }
                if baseline.exit.is_some() && target.exit.is_some() {
                    let base_tpass = baseline.count("TPASS");
                    let target_tpass = target.count("TPASS");
                    if target_tpass < base_tpass {
                        ok = false;
                        details.push(json!(format!(
                            "assertions reduced: {name} {arch}/{libc}: TPASS {base_tpass} -> \
                             {target_tpass} (outcome {base_outcome} -> {target_outcome})"
                        )));
                    }
                    for kind in ["TFAIL", "TBROK"] {
                        let before = baseline.count(kind);
                        let after = target.count(kind);
                        if after > before {
                            ok = false;
                            details.push(json!(format!(
                                "assertions increased: {name} {arch}/{libc}: {kind} {before} -> \
                                 {after} (outcome {base_outcome} -> {target_outcome})"
                            )));
                        }
                    }
                }
            }
        }
    }
    check(ok, details)
}

fn has_unixbench_measurement(log: &str, libc: &str) -> bool {
    let group = format!("unixbench-{libc}");
    let mut active: Option<String> = None;
    for line in log.lines() {
        let line = line.trim();
        if let Some(captures) = GROUP_LINE.captures(line) {
            if &captures[1] == "START" {
                active = Some(captures[2].to_owned());
            } else if active.as_deref() == Some(&captures[2]) {
                active = None;
            }
            continue;
        }
        if active.as_deref() == Some(&group) && UNIXBENCH.is_match(line) {
            return true;
        }
    }
    false
}

fn evaluate_following_groups(input: &ComparisonInput) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    let expected_names: BTreeSet<&str> = FOLLOWING_GROUPS.iter().map(|(_, name)| *name).collect();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(run) = input.runs.get(&k) else {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
                continue;
            };
            let log = match read_clean_log(run, arch) {
                Ok(log) => log,
                Err(error) => {
                    ok = false;
                    details.push(json!(format!("{variant}/{arch} cannot read log: {error}")));
                    continue;
                }
            };
            let mut cursor = 0usize;
            for (line_number, line) in log.lines().enumerate() {
                let line = line.trim();
                let Some(captures) = GROUP_LINE.captures(line) else {
                    continue;
                };
                let action = &captures[1];
                let name = &captures[2];
                if !expected_names.contains(name) {
                    continue;
                }
                if cursor < FOLLOWING_GROUPS.len()
                    && action == FOLLOWING_GROUPS[cursor].0
                    && name == FOLLOWING_GROUPS[cursor].1
                {
                    cursor += 1;
                } else {
                    ok = false;
                    let expected = FOLLOWING_GROUPS
                        .get(cursor)
                        .map(|(action, name)| format!("{action} {name}"))
                        .unwrap_or_else(|| "no further group".into());
                    details.push(json!(format!(
                        "{variant}/{arch} log:{}: unexpected group {action} {name}, expected \
                         {expected}",
                        line_number + 1
                    )));
                }
            }
            if cursor != FOLLOWING_GROUPS.len() {
                ok = false;
                let missing = FOLLOWING_GROUPS[cursor..]
                    .iter()
                    .map(|(action, name)| format!("{action} {name}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                details.push(json!(format!(
                    "{variant}/{arch} log is missing group sequence: {missing}"
                )));
            }
            for libc in LIBCS {
                let summary_has = run
                    .summary
                    .get("unixbench")
                    .and_then(|unixbench| unixbench.get(libc))
                    .and_then(Value::as_array)
                    .is_some_and(|values| !values.is_empty());
                if !summary_has && !has_unixbench_measurement(&log, libc) {
                    ok = false;
                    details.push(json!(format!(
                        "{variant}/{arch}: no non-empty summary.unixbench.{libc} or measurement \
                         line"
                    )));
                }
            }
        }
    }
    check(ok, details)
}

fn evaluate_total_and_ltp_time(
    input: &ComparisonInput,
    timelines: &BTreeMap<(String, String), Timeline>,
) -> (bool, Vec<Value>) {
    let mut ok = true;
    let mut details = Vec::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let Some(timeline) = timelines.get(&k) else {
                ok = false;
                details.push(json!(format!("missing timeline {variant}/{arch}")));
                continue;
            };
            if !input.runs.contains_key(&k) {
                ok = false;
                details.push(json!(format!("missing run {variant}/{arch}")));
            }
            if !timeline.errors.is_empty() {
                ok = false;
                for error in &timeline.errors {
                    details.push(json!(format!("{variant}/{arch}: {error}")));
                }
            }
            let total_ok = timeline
                .total_s
                .is_some_and(|value| value.is_finite() && value > 0.0);
            if !total_ok {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch}: total_s {:?} is not finite > 0",
                    timeline.total_s
                )));
            }
            let ltp_ok = timeline
                .ltp_s
                .is_some_and(|value| value.is_finite() && value > 0.0);
            if !ltp_ok {
                ok = false;
                details.push(json!(format!(
                    "{variant}/{arch}: ltp_s {:?} is not finite > 0",
                    timeline.ltp_s
                )));
            }
        }
    }
    check(ok, details)
}

struct BudgetPolicy {
    total_limit_s: f64,
    ltp_limit_s: f64,
    safety_margin_s: f64,
}

fn validate_budget(budget: &Value) -> std::result::Result<BudgetPolicy, Vec<String>> {
    let mut errors = Vec::new();
    if !budget.is_object() {
        return Err(vec!["budget is not an object".into()]);
    }
    match budget.get("sha256").and_then(Value::as_str) {
        Some(value) if is_hex64_str(value) => {}
        _ => errors.push("budget.sha256 is not a 64-digit hex digest".into()),
    }
    let Some(policy) = budget.get("policy").filter(|value| value.is_object()) else {
        errors.push("budget.policy missing or not an object".into());
        return Err(errors);
    };
    if policy.get("version").and_then(Value::as_u64) != Some(1) {
        errors.push("policy.version must be 1".into());
    }
    if policy.get("profile").and_then(Value::as_str) != Some("contest") {
        errors.push("policy.profile must be contest".into());
    }
    let mut read_number = |key: &str| -> Option<f64> {
        match policy
            .get(key)
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite())
        {
            Some(value) => Some(value),
            None => {
                errors.push(format!("policy.{key} missing or non-finite"));
                None
            }
        }
    };
    let total_limit = read_number("total_time_limit_s");
    let ltp_limit = read_number("ltp_time_limit_s");
    let safety_margin = read_number("safety_margin_s");
    if let Some(value) = total_limit
        && value <= 0.0
    {
        errors.push("policy.total_time_limit_s must be > 0".into());
    }
    if let Some(value) = ltp_limit
        && value <= 0.0
    {
        errors.push("policy.ltp_time_limit_s must be > 0".into());
    }
    if let Some(value) = safety_margin {
        if value < 0.0 {
            errors.push("policy.safety_margin_s must be >= 0".into());
        }
        if let Some(limit) = total_limit
            && value >= limit
        {
            errors.push("policy.safety_margin_s must be less than total_time_limit_s".into());
        }
        if let Some(limit) = ltp_limit
            && value >= limit
        {
            errors.push("policy.safety_margin_s must be less than ltp_time_limit_s".into());
        }
    }
    match policy
        .get("approved_by")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(_) => {}
        None => errors.push("policy.approved_by missing or empty".into()),
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(BudgetPolicy {
        total_limit_s: total_limit.unwrap_or_default(),
        ltp_limit_s: ltp_limit.unwrap_or_default(),
        safety_margin_s: safety_margin.unwrap_or_default(),
    })
}

fn margin_check(
    actual: Option<f64>,
    limit: f64,
    margin: f64,
    label: &str,
) -> (Option<f64>, Vec<String>) {
    let mut violations = Vec::new();
    let Some(actual) = actual.filter(|value| value.is_finite()) else {
        violations.push(format!("{label}_s_unavailable"));
        return (None, violations);
    };
    if actual <= 0.0 {
        violations.push(format!("{label}_s_nonpositive"));
    }
    let remaining = limit - margin - actual;
    if !remaining.is_finite() {
        violations.push(format!("{label}_remaining_nonfinite"));
        return (None, violations);
    }
    if remaining < 0.0 {
        violations.push(format!("{label}_limit_exceeded"));
    }
    (Some(remaining), violations)
}

fn evaluate_confirmed_budget(
    input: &ComparisonInput,
    timelines: &BTreeMap<(String, String), Timeline>,
) -> (bool, Vec<Value>, Vec<String>) {
    let mut ok = true;
    let mut details = Vec::new();
    let mut extra_blockers = Vec::new();
    match &input.budget {
        None => {
            ok = false;
            extra_blockers.push("budget_unknown".into());
            details.push(json!("budget is missing"));
        }
        Some(budget) => {
            if !input.budget_trusted {
                ok = false;
                extra_blockers.push("untrusted_budget_input".into());
                details.push(json!("budget input is not trusted"));
            }
            match validate_budget(budget) {
                Err(errors) => {
                    ok = false;
                    details.extend(errors.into_iter().map(|error| json!(error)));
                }
                Ok(policy) => {
                    for variant in VARIANTS {
                        for arch in ARCHES {
                            let k = key(variant, arch);
                            let timeline = timelines.get(&k);
                            let total_actual = timeline.and_then(|t| t.total_s);
                            let ltp_actual = timeline.and_then(|t| t.ltp_s);
                            let (total_remaining, mut violations) = margin_check(
                                total_actual,
                                policy.total_limit_s,
                                policy.safety_margin_s,
                                "total",
                            );
                            let (ltp_remaining, ltp_violations) = margin_check(
                                ltp_actual,
                                policy.ltp_limit_s,
                                policy.safety_margin_s,
                                "ltp",
                            );
                            violations.extend(ltp_violations);
                            if !violations.is_empty() {
                                ok = false;
                            }
                            details.push(json!({
                                "variant": variant,
                                "arch": arch,
                                "total_s": number(total_actual),
                                "ltp_s": number(ltp_actual),
                                "total_limit_s": policy.total_limit_s,
                                "ltp_limit_s": policy.ltp_limit_s,
                                "safety_margin_s": policy.safety_margin_s,
                                "total_remaining_s": number(total_remaining),
                                "ltp_remaining_s": number(ltp_remaining),
                                "violations": violations,
                            }));
                        }
                    }
                }
            }
        }
    }
    (ok, details, extra_blockers)
}

pub fn evaluate(input: &ComparisonInput) -> Result<Value> {
    let binding = parse_binding(input);
    let mut timelines = BTreeMap::new();
    for variant in VARIANTS {
        for arch in ARCHES {
            let k = key(variant, arch);
            let timeline = match input.runs.get(&k) {
                Some(run) => read_timeline(run, arch),
                None => Timeline::default(),
            };
            timelines.insert(k, timeline);
        }
    }

    let results: [(&str, (bool, Vec<Value>)); 12] = [
        ("isolated_timing", evaluate_isolated_timing(input)),
        (
            "matched_build_inputs",
            evaluate_matched_build_inputs(input, &binding),
        ),
        ("snapshot", evaluate_snapshot(input)),
        ("loaded_elf", evaluate_loaded_elf(input)),
        (
            "embedded_manifest",
            evaluate_embedded_manifest(input, &binding),
        ),
        (
            "full_prefix_and_disk_order",
            evaluate_full_prefix_and_disk_order(input),
        ),
        ("unique_status", evaluate_unique_status(input)),
        (
            "strict_additions",
            evaluate_strict_additions(input, &binding),
        ),
        ("cleanup", evaluate_cleanup(input)),
        (
            "existing_coverage_and_assertions",
            evaluate_existing_coverage(input, &binding),
        ),
        ("following_groups", evaluate_following_groups(input)),
        (
            "total_and_ltp_time",
            evaluate_total_and_ltp_time(input, &timelines),
        ),
    ];
    let (budget_passed, budget_details, budget_blockers) =
        evaluate_confirmed_budget(input, &timelines);

    let mut checks = Map::new();
    let mut blockers = BTreeSet::new();
    let mut all_passed = true;
    for (name, (passed, details)) in results {
        if !passed {
            all_passed = false;
            blockers.insert(name.to_owned());
        }
        checks.insert(
            name.to_owned(),
            json!({"passed": passed, "details": details}),
        );
    }
    if !budget_passed {
        all_passed = false;
        blockers.insert("confirmed_budget_margin".to_owned());
    }
    checks.insert(
        "confirmed_budget_margin".to_owned(),
        json!({"passed": budget_passed, "details": budget_details}),
    );
    for blocker in budget_blockers {
        blockers.insert(blocker);
    }
    debug_assert_eq!(checks.len(), CHECK_NAMES.len());

    let mut measurements = Map::new();
    for variant in VARIANTS {
        let mut by_arch = Map::new();
        for arch in ARCHES {
            let timeline = timelines.get(&key(variant, arch));
            by_arch.insert(
                arch.to_owned(),
                json!({
                    "total_s": number(timeline.and_then(|t| t.total_s)),
                    "ltp_s": number(timeline.and_then(|t| t.ltp_s)),
                }),
            );
        }
        measurements.insert(variant.to_owned(), Value::Object(by_arch));
    }

    let mut runs = Vec::new();
    for (variant, arch) in crate::contest::SERIAL_ORDER {
        let run = input.runs.get(&key(variant, arch));
        runs.push(json!({
            "variant": variant,
            "arch": arch,
            "run_id": run.map(|r| r.id.as_str()),
            "directory": run.map(|r| r.directory.as_str()),
            "fingerprint": run.map(|r| r.fingerprint.as_str()),
            "source_tree": run.and_then(|r| r.tree.as_deref()),
            "revision": run.and_then(|r| r.revision.as_deref()),
        }));
    }

    let verified = all_passed && blockers.is_empty() && binding.errors.is_empty();
    Ok(json!({
        "schema_version": 1,
        "plan_id": input.plan_id,
        "plan": input.plan,
        "budget": input.budget,
        "runs": runs,
        "measurements": measurements,
        "checks": checks,
        "blockers": blockers,
        "verified": verified,
    }))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;

    const BASELINE: [&str; 2] = ["base_a.sh", "base_b.sh"];
    const NEW_CASE: &str = "new_c.sh";

    fn hash(ch: char) -> String {
        ch.to_string().repeat(64)
    }

    fn default_log(expected: &[String]) -> String {
        let mut log = String::new();
        log.push_str(&format!(
            "\x1b[32mLTP profile: contest ({} requested)\x1b[0m\r\n",
            expected.len()
        ));
        for libc in LIBCS {
            log.push_str(&format!("#### OS COMP TEST GROUP START ltp-{libc} ####\n"));
            for name in expected {
                log.push_str(&format!("RUN LTP CASE {name}\nFAIL LTP CASE {name} : 0\n"));
            }
            log.push_str(&format!("#### OS COMP TEST GROUP END ltp-{libc} ####\n"));
        }
        log.push_str(&format!(
            "LTP profile: contest ({} executed, {} requested)\n",
            expected.len(),
            expected.len()
        ));
        for libc in LIBCS {
            log.push_str(&format!(
                "#### OS COMP TEST GROUP START lmbench-{libc} ####\n#### OS COMP TEST GROUP END \
                 lmbench-{libc} ####\n"
            ));
        }
        for libc in LIBCS {
            log.push_str(&format!(
                "#### OS COMP TEST GROUP START unixbench-{libc} ####\nUnixbench Simple read \
                 test(1): 123.45\n#### OS COMP TEST GROUP END unixbench-{libc} ####\n"
            ));
        }
        log
    }

    fn default_timeline() -> String {
        "0.000 boot\n10.000 #### OS COMP TEST GROUP START ltp-musl ####\n40.000 #### OS COMP TEST \
         GROUP END ltp-glibc ####\n90.000 #### OS COMP TEST GROUP START unixbench-glibc \
         ####\n100.000 done\n"
            .into()
    }

    fn default_budget() -> Value {
        json!({
            "sha256": hash('9'),
            "policy": {
                "version": 1,
                "profile": "contest",
                "total_time_limit_s": 200.0,
                "ltp_time_limit_s": 100.0,
                "safety_margin_s": 10.0,
                "approved_by": "maintainer",
            }
        })
    }

    fn make_attempt(
        arch: &str,
        libc: &str,
        name: &str,
        ordinal: usize,
        start: usize,
        log: &str,
    ) -> Attempt {
        Attempt {
            arch: arch.into(),
            libc: libc.into(),
            name: name.into(),
            ordinal,
            log: log.into(),
            start: Some(start),
            end: Some(start + 1),
            exit: Some(0),
            timeout: false,
            cleaned: Some(true),
            assertions: BTreeMap::from([("TPASS".into(), vec![start + 1])]),
            errors: Vec::new(),
        }
    }

    fn refresh_summary(run: &mut Run) {
        let mut ltp = Map::new();
        for libc in LIBCS {
            let expected_len = run.manifest["expected"][libc]
                .as_array()
                .map_or(0, Vec::len) as u64;
            let attempts: Vec<&Attempt> = run
                .attempts
                .iter()
                .filter(|attempt| attempt.libc == libc)
                .collect();
            let started = attempts
                .iter()
                .filter(|attempt| attempt.start.is_some())
                .count() as u64;
            let statuses = attempts
                .iter()
                .filter(|attempt| attempt.exit.is_some())
                .count() as u64;
            let nonzero = attempts
                .iter()
                .filter(|attempt| attempt.exit.is_some_and(|code| code != 0))
                .count() as u64;
            let timeouts = attempts.iter().filter(|attempt| attempt.timeout).count() as u64;
            ltp.insert(
                libc.to_owned(),
                json!({
                    "expected": expected_len,
                    "started": started,
                    "statuses": statuses,
                    "nonzero": nonzero,
                    "timeouts": timeouts,
                }),
            );
        }
        run.summary["ltp"] = Value::Object(ltp);
    }

    struct Source<'a> {
        commit: &'a str,
        tree: &'a str,
        baseline_sha: &'a str,
        target_sha: &'a str,
    }

    fn make_run(
        tmp: &TempDir,
        variant: &str,
        arch: &str,
        expected: &[String],
        source: &Source<'_>,
    ) -> Run {
        let (runner_ch, elf_ch) = match (variant, arch) {
            ("baseline", "rv") => ('1', '5'),
            ("baseline", "la") => ('2', '6'),
            ("target", "rv") => ('3', '7'),
            ("target", "la") => ('4', '8'),
            _ => unreachable!(),
        };
        let container_id = format!("sha256:{}", hash('c'));
        let image_sha = hash(if arch == "rv" { 'd' } else { 'e' });
        let manifest_sha = if variant == "baseline" {
            source.baseline_sha
        } else {
            source.target_sha
        };
        let commit = source.commit;
        let tree = source.tree;
        let dir = tmp.path().join(format!("{variant}-{arch}"));
        fs::create_dir_all(&dir).unwrap();
        let log_name = format!("{arch}.log");
        let qemu = if arch == "rv" {
            "qemu-system-riscv64"
        } else {
            "qemu-system-loongarch64"
        };
        let mut run = Run {
            id: format!("{variant}-{arch}"),
            fingerprint: hash('f'),
            directory: dir.to_string_lossy().into_owned(),
            mode: "full".into(),
            revision: Some(commit.into()),
            tree: Some(tree.into()),
            source_verified: true,
            manifest: json!({
                "run_id": format!("{variant}-{arch}"),
                "arch": arch,
                "revision": commit,
                "source_tree": tree,
                "source_verified": true,
                "profile": "contest",
                "contest_manifest_sha256": manifest_sha,
                "mode": "full",
                "container": "contest-env",
                "container_id": container_id,
                "image_sha256": image_sha,
                "elf_sha256": hash(elf_ch),
                "runner_sha256": hash(runner_ch),
                "qemu_version": "9.2.1",
                "launch_check": "passed",
                "qemu_command": [qemu, "-snapshot", "-nographic"],
                "artifact_conflicts": [],
                "timing_exclusive": true,
                "build_environment": {
                    "LTP_PROFILE": "contest",
                    "RUSTUP_TOOLCHAIN": "toolchain-1",
                },
                "environment": {
                    "MEM": "1G",
                    "SMP": "4",
                    "SNAPSHOT": "y",
                    "RUSTUP_TOOLCHAIN": "toolchain-1",
                    "LTP_PROFILE": "contest",
                },
                "expected": {
                    "musl": expected,
                    "glibc": expected,
                },
            }),
            summary: json!({
                "mode": "full",
                "complete": true,
                "errors": [],
                "unixbench": {
                    "musl": ["Simple read"],
                    "glibc": ["Simple read"],
                },
            }),
            complete: Some(true),
            errors: Vec::new(),
            test_diagnostics: Vec::new(),
            attempts: Vec::new(),
            files: BTreeMap::new(),
        };
        for libc in LIBCS {
            let start_base = if libc == "musl" { 10 } else { 100 };
            for (index, name) in expected.iter().enumerate() {
                let start = start_base + index * 10;
                run.attempts
                    .push(make_attempt(arch, libc, name, index + 1, start, &log_name));
            }
        }
        refresh_summary(&mut run);
        fs::write(dir.join(format!("{arch}.log")), default_log(expected)).unwrap();
        fs::write(dir.join(format!("{arch}-timeline.log")), default_timeline()).unwrap();
        run
    }

    struct Fixture {
        _tmp: TempDir,
        plan_id: String,
        plan: Value,
        baseline_manifest: Vec<String>,
        target_manifest: Vec<String>,
        runs: BTreeMap<(String, String), Run>,
        order: Vec<(String, String)>,
        budget: Option<Value>,
        budget_trusted: bool,
    }

    impl Fixture {
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let commit = "1".repeat(40);
            let tree = "2".repeat(40);
            let baseline_manifest: Vec<String> =
                BASELINE.iter().map(|name| (*name).to_owned()).collect();
            let mut target_manifest = baseline_manifest.clone();
            target_manifest.push(NEW_CASE.into());
            target_manifest.sort();
            let baseline_sha = hash('a');
            let target_sha = hash('b');
            let source = Source {
                commit: &commit,
                tree: &tree,
                baseline_sha: &baseline_sha,
                target_sha: &target_sha,
            };
            let mut runs = BTreeMap::new();
            for variant in VARIANTS {
                for arch in ARCHES {
                    let expected = if variant == "baseline" {
                        &baseline_manifest
                    } else {
                        &target_manifest
                    };
                    runs.insert(
                        key(variant, arch),
                        make_run(&tmp, variant, arch, expected, &source),
                    );
                }
            }
            let plan = json!({
                "version": 1,
                "rules": 1,
                "commit": commit,
                "tree": tree,
                "profile": "contest",
                "execution_order": "runner_disk_order",
                "baseline_sha256": baseline_sha,
                "baseline_count": baseline_manifest.len(),
                "target_sha256": target_sha,
                "target_count": target_manifest.len(),
                "cases": [NEW_CASE],
                "confirmed_budget": null,
                "environment": {
                    "profile": "contest",
                    "container_image": "contest-env",
                    "container_id": format!("sha256:{}", hash('c')),
                    "toolchain": "toolchain-1",
                    "test_disks": {"rv": hash('d'), "la": hash('e')},
                },
            });
            let order = vec![
                key("baseline", "rv"),
                key("target", "rv"),
                key("baseline", "la"),
                key("target", "la"),
            ];
            Self {
                _tmp: tmp,
                plan_id: "v1:test".into(),
                plan,
                baseline_manifest,
                target_manifest,
                runs,
                order,
                budget: Some(default_budget()),
                budget_trusted: true,
            }
        }

        fn input(&self) -> ComparisonInput {
            ComparisonInput {
                plan_id: self.plan_id.clone(),
                plan: self.plan.clone(),
                baseline_manifest: self.baseline_manifest.clone(),
                target_manifest: self.target_manifest.clone(),
                runs: self.runs.clone(),
                order: self.order.clone(),
                budget: self.budget.clone(),
                budget_trusted: self.budget_trusted,
            }
        }

        fn run_mut(&mut self, variant: &str, arch: &str) -> &mut Run {
            self.runs.get_mut(&key(variant, arch)).unwrap()
        }

        fn log_path(&self, variant: &str, arch: &str) -> PathBuf {
            Path::new(&self.runs[&key(variant, arch)].directory).join(format!("{arch}.log"))
        }

        fn timeline_path(&self, variant: &str, arch: &str) -> PathBuf {
            Path::new(&self.runs[&key(variant, arch)].directory)
                .join(format!("{arch}-timeline.log"))
        }
    }

    fn attempt_mut<'a>(
        fixture: &'a mut Fixture,
        variant: &str,
        arch: &str,
        libc: &str,
        name: &str,
    ) -> &'a mut Attempt {
        fixture
            .run_mut(variant, arch)
            .attempts
            .iter_mut()
            .find(|attempt| attempt.libc == libc && attempt.name == name)
            .unwrap()
    }

    fn check_passed(value: &Value, name: &str) -> bool {
        value["checks"][name]["passed"].as_bool().unwrap()
    }

    fn assert_failed(value: &Value, name: &str) {
        assert!(
            !check_passed(value, name),
            "{name} unexpectedly passed: {value:#}"
        );
        assert_eq!(value["verified"], false);
        let blockers = value["blockers"].as_array().unwrap();
        assert!(
            blockers.contains(&json!(name)),
            "blockers missing {name}: {blockers:?}"
        );
    }

    fn assert_fails_after(name: &str, mutate: impl FnOnce(&mut Fixture)) {
        let mut fixture = Fixture::new();
        mutate(&mut fixture);
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, name);
    }

    #[test]
    fn complete_synthetic_matrix_verifies_and_reports_structure() {
        let fixture = Fixture::new();
        let value = evaluate(&fixture.input()).unwrap();
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["plan_id"], "v1:test");
        assert_eq!(value["plan"], fixture.plan);
        assert_eq!(value["budget"], fixture.budget.clone().unwrap());
        assert_eq!(value["verified"], true, "{value:#}");
        assert_eq!(value["blockers"], json!([]));
        let checks = value["checks"].as_object().unwrap();
        assert_eq!(checks.len(), 13);
        for name in CHECK_NAMES {
            let entry = &value["checks"][name];
            assert!(entry["passed"].is_boolean(), "{name}");
            assert!(entry["details"].is_array(), "{name}");
            assert!(entry["passed"].as_bool().unwrap(), "{name}: {entry}");
        }
        let runs = value["runs"].as_array().unwrap();
        assert_eq!(runs.len(), 4);
        for run in runs {
            for field in [
                "variant",
                "arch",
                "run_id",
                "directory",
                "fingerprint",
                "source_tree",
                "revision",
            ] {
                assert!(run.get(field).is_some(), "run missing {field}: {run}");
            }
        }
        assert_eq!(runs[0]["run_id"], "baseline-rv");
        assert_eq!(runs[3]["run_id"], "target-la");
        for variant in VARIANTS {
            for arch in ARCHES {
                assert_eq!(
                    value["measurements"][variant][arch]["total_s"].as_f64(),
                    Some(100.0)
                );
                assert_eq!(
                    value["measurements"][variant][arch]["ltp_s"].as_f64(),
                    Some(30.0)
                );
            }
        }
        let budget_details = value["checks"]["confirmed_budget_margin"]["details"]
            .as_array()
            .unwrap();
        let baseline_rv = budget_details
            .iter()
            .find(|entry| entry["variant"] == "baseline" && entry["arch"] == "rv")
            .unwrap();
        assert_eq!(baseline_rv["total_remaining_s"].as_f64(), Some(90.0));
        assert_eq!(baseline_rv["ltp_remaining_s"].as_f64(), Some(60.0));
        assert_eq!(baseline_rv["violations"], json!([]));
    }

    #[test]
    fn isolated_timing_requires_exact_unique_order_and_exclusive_manifests() {
        assert_fails_after("isolated_timing", |fixture| fixture.order.swap(1, 2));
        let mut fixture = Fixture::new();
        fixture.order.pop();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "isolated_timing");

        let mut fixture = Fixture::new();
        fixture.order.push(key("baseline", "rv"));
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "isolated_timing");

        assert_fails_after("isolated_timing", |fixture| {
            fixture.run_mut("target", "la").manifest["timing_exclusive"] = json!(false);
        });
    }

    #[test]
    fn matched_build_inputs_checks_plan_lists_consistency_and_expected_manifests() {
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("baseline", "rv").source_verified = false;
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "rv").revision = Some("f".repeat(40));
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "la").manifest["contest_manifest_sha256"] = json!(hash('e'));
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("baseline", "la").tree = Some("3".repeat(40));
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("baseline", "rv").manifest["expected"]["musl"] = json!(["base_a.sh"]);
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "la").manifest["environment"]["MEM"] = json!("2G");
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("baseline", "rv").manifest["source_conflict"] = json!(true);
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("baseline", "la").manifest["build_environment"]["LTP_PROFILE"] =
                json!("other");
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "rv").manifest["container_id"] = json!(hash('8'));
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("baseline", "rv").manifest["container"] = json!("other-env");
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "la").manifest["environment"]["RUSTUP_TOOLCHAIN"] =
                json!("other-toolchain");
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "la").manifest["image_sha256"] = json!(hash('f'));
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["environment"]["test_disks"]["rv"] = json!(hash('f'));
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["environment"]["container_image"] = json!("other-env");
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["environment"]["toolchain"] = json!("other-toolchain");
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["environment"] = Value::Null;
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.run_mut("target", "la").manifest["artifact_conflicts"] = json!(["elf"]);
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.baseline_manifest = vec!["base_b.sh".into(), "base_a.sh".into()];
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["baseline_count"] = json!(1);
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["cases"] = json!(["other.sh"]);
        });
        assert_fails_after("matched_build_inputs", |fixture| {
            fixture.plan["cases"] = json!([]);
        });
    }

    #[test]
    fn snapshot_requires_y_launch_check_and_qemu_snapshot_argument() {
        assert_fails_after("snapshot", |fixture| {
            fixture.run_mut("baseline", "rv").manifest["environment"]["SNAPSHOT"] = json!("n");
        });
        assert_fails_after("snapshot", |fixture| {
            fixture.run_mut("target", "la").manifest["launch_check"] = json!("failed");
        });
        assert_fails_after("snapshot", |fixture| {
            fixture.run_mut("baseline", "la").manifest["qemu_command"] =
                json!(["qemu-system-loongarch64", "-nographic"]);
        });
    }

    #[test]
    fn loaded_elf_requires_hashes_clean_summaries_and_reembedded_runner() {
        let mut fixture = Fixture::new();
        let baseline_runner =
            fixture.runs[&key("baseline", "rv")].manifest["runner_sha256"].clone();
        fixture.run_mut("target", "rv").manifest["runner_sha256"] = baseline_runner;
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "loaded_elf");
        assert!(
            value["checks"]["loaded_elf"]["details"]
                .to_string()
                .contains("runner_sha256 are identical")
        );
        assert_fails_after("loaded_elf", |fixture| {
            fixture.run_mut("baseline", "rv").manifest["elf_sha256"] = json!("xyz");
        });
        assert_fails_after("loaded_elf", |fixture| {
            fixture.run_mut("target", "la").manifest["runner_sha256"] = json!("bad");
        });
        assert_fails_after("loaded_elf", |fixture| {
            fixture.run_mut("baseline", "la").manifest["artifact_conflicts"] = json!(["image"]);
        });
        assert_fails_after("loaded_elf", |fixture| {
            fixture.run_mut("target", "rv").summary["complete"] = json!(false);
        });
        assert_fails_after("loaded_elf", |fixture| {
            fixture.run_mut("target", "la").summary["errors"] = json!(["host timeout"]);
        });
        assert_fails_after("loaded_elf", |fixture| {
            fixture
                .run_mut("baseline", "rv")
                .errors
                .push("missing artifact".into());
        });
    }

    #[test]
    fn embedded_manifest_checks_runner_profile_lines_and_manifest_identity() {
        assert_fails_after("embedded_manifest", |fixture| {
            fixture.run_mut("baseline", "rv").manifest["profile"] = json!("release");
        });
        assert_fails_after("embedded_manifest", |fixture| {
            fixture.run_mut("target", "la").manifest["contest_manifest_sha256"] = json!(hash('a'));
        });
        assert_fails_after("embedded_manifest", |fixture| {
            fixture.run_mut("target", "rv").manifest["expected"]["glibc"] = json!(["base_a.sh"]);
        });
        let fixture = Fixture::new();
        let path = fixture.log_path("baseline", "rv");
        let log = default_log(&fixture.baseline_manifest).replace("(2 requested)", "(3 requested)");
        fs::write(&path, log).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "embedded_manifest");

        let fixture = Fixture::new();
        let path = fixture.log_path("target", "la");
        let log = default_log(&fixture.target_manifest)
            .replace("LTP profile: contest (3 executed, 3 requested)\n", "");
        fs::write(&path, log).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "embedded_manifest");

        let fixture = Fixture::new();
        let path = fixture.log_path("target", "rv");
        let log = default_log(&fixture.target_manifest)
            .replace("(3 executed, 3 requested)", "(4 executed, 3 requested)");
        fs::write(&path, log).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "embedded_manifest");

        let fixture = Fixture::new();
        fs::remove_file(fixture.log_path("baseline", "la")).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "embedded_manifest");
        assert!(
            value["checks"]["embedded_manifest"]["details"]
                .to_string()
                .contains("cannot read log")
        );
    }

    #[test]
    fn full_prefix_and_disk_order_rejects_wrong_positions_boundaries_and_libc_order() {
        assert_fails_after("full_prefix_and_disk_order", |fixture| {
            attempt_mut(fixture, "target", "rv", "musl", "base_a.sh").name = "base_b.sh".into();
        });
        assert_fails_after("full_prefix_and_disk_order", |fixture| {
            let attempt = attempt_mut(fixture, "target", "la", "musl", NEW_CASE);
            attempt.start = Some(10);
            attempt.end = Some(10);
        });
        assert_fails_after("full_prefix_and_disk_order", |fixture| {
            for attempt in fixture
                .run_mut("baseline", "rv")
                .attempts
                .iter_mut()
                .filter(|attempt| attempt.libc == "glibc")
            {
                attempt.start = Some(5);
                attempt.end = Some(6);
            }
        });
        assert_fails_after("full_prefix_and_disk_order", |fixture| {
            attempt_mut(fixture, "baseline", "rv", "musl", "base_a.sh")
                .errors
                .push("bad boundary".into());
        });
        assert_fails_after("full_prefix_and_disk_order", |fixture| {
            fixture.run_mut("target", "rv").mode = "runner".into();
        });
        assert_fails_after("full_prefix_and_disk_order", |fixture| {
            fixture.run_mut("baseline", "la").summary["complete"] = json!(false);
        });
    }

    #[test]
    fn unique_status_rejects_missing_duplicate_or_inconsistent_statuses() {
        assert_fails_after("unique_status", |fixture| {
            attempt_mut(fixture, "target", "la", "musl", "base_a.sh").exit = None;
        });
        assert_fails_after("unique_status", |fixture| {
            attempt_mut(fixture, "baseline", "rv", "musl", "base_a.sh").end = None;
        });
        assert_fails_after("unique_status", |fixture| {
            let duplicate = fixture.runs[&key("target", "rv")].attempts[0].clone();
            fixture.run_mut("target", "rv").attempts.push(duplicate);
        });
        assert_fails_after("unique_status", |fixture| {
            attempt_mut(fixture, "baseline", "rv", "musl", "base_a.sh").exit = Some(1);
        });
        assert_fails_after("unique_status", |fixture| {
            attempt_mut(fixture, "baseline", "la", "glibc", "base_b.sh").timeout = true;
        });
        assert_fails_after("unique_status", |fixture| {
            attempt_mut(fixture, "target", "rv", "musl", "base_a.sh")
                .errors
                .push("duplicate or invalid status".into());
        });
    }

    #[test]
    fn strict_additions_requires_all_four_target_cells_to_be_strictly_passing() {
        assert_fails_after("strict_additions", |fixture| {
            let attempt = attempt_mut(fixture, "target", "rv", "musl", NEW_CASE);
            attempt.assertions.insert("TCONF".into(), vec![7]);
        });
        assert_fails_after("strict_additions", |fixture| {
            let attempt = attempt_mut(fixture, "target", "la", "glibc", NEW_CASE);
            attempt.assertions.insert("TWARN".into(), vec![7]);
        });
        assert_fails_after("strict_additions", |fixture| {
            let attempt = attempt_mut(fixture, "target", "la", "musl", NEW_CASE);
            attempt.assertions.remove("TPASS");
        });
        assert_fails_after("strict_additions", |fixture| {
            attempt_mut(fixture, "target", "rv", "glibc", NEW_CASE)
                .errors
                .push("conflict".into());
        });
        assert_fails_after("strict_additions", |fixture| {
            attempt_mut(fixture, "target", "rv", "glibc", NEW_CASE).cleaned = Some(false);
        });
        assert_fails_after("strict_additions", |fixture| {
            attempt_mut(fixture, "target", "la", "glibc", NEW_CASE).exit = Some(1);
        });
        assert_fails_after("strict_additions", |fixture| {
            attempt_mut(fixture, "target", "la", "glibc", NEW_CASE).timeout = true;
        });
        let mut fixture = Fixture::new();
        fixture.plan["cases"] = json!([]);
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "strict_additions");
        assert!(
            value["checks"]["strict_additions"]["details"]
                .to_string()
                .contains("plan.cases is empty")
        );
    }

    #[test]
    fn cleanup_rejects_unproven_cleanup_and_conflict_keywords() {
        assert_fails_after("cleanup", |fixture| {
            attempt_mut(fixture, "baseline", "rv", "musl", "base_a.sh").cleaned = Some(false);
        });
        assert_fails_after("cleanup", |fixture| {
            attempt_mut(fixture, "target", "la", "glibc", NEW_CASE)
                .errors
                .push("session cleanup incomplete".into());
        });
        assert_fails_after("cleanup", |fixture| {
            fixture.run_mut("baseline", "la").summary["errors"] = json!(["boundary conflict"]);
        });
        assert_fails_after("cleanup", |fixture| {
            fixture
                .run_mut("target", "rv")
                .errors
                .push("interrupted group".into());
        });
    }

    #[test]
    fn existing_coverage_and_assertions_detect_degrades_losses_and_assertion_changes() {
        let mut fixture = Fixture::new();
        {
            let attempt = attempt_mut(&mut fixture, "target", "rv", "musl", "base_a.sh");
            attempt.exit = Some(1);
            attempt.assertions.insert("TFAIL".into(), vec![9]);
        }
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "existing_coverage_and_assertions");
        let details = value["checks"]["existing_coverage_and_assertions"]["details"].to_string();
        assert!(
            details.contains("base_a.sh")
                && details.contains("rv/musl")
                && details.contains("passing")
                && details.contains("failed"),
            "{details}"
        );

        assert_fails_after("existing_coverage_and_assertions", |fixture| {
            let attempt = attempt_mut(fixture, "target", "la", "glibc", "base_b.sh");
            attempt.start = None;
            attempt.exit = None;
        });
        let mut fixture = Fixture::new();
        {
            let attempt = attempt_mut(&mut fixture, "baseline", "rv", "musl", "base_a.sh");
            attempt.assertions.insert("TPASS".into(), vec![2, 8]);
        }
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "existing_coverage_and_assertions");
        let details = value["checks"]["existing_coverage_and_assertions"]["details"].to_string();
        assert!(details.contains("TPASS 2 -> 1"), "{details}");

        let mut fixture = Fixture::new();
        {
            let attempt = attempt_mut(&mut fixture, "baseline", "rv", "musl", "base_a.sh");
            attempt.exit = Some(1);
            attempt.assertions = BTreeMap::from([("TFAIL".into(), vec![8])]);
        }
        {
            let attempt = attempt_mut(&mut fixture, "target", "rv", "musl", "base_a.sh");
            attempt.exit = Some(1);
            attempt.assertions = BTreeMap::from([("TFAIL".into(), vec![8, 9])]);
        }
        refresh_summary(fixture.run_mut("baseline", "rv"));
        refresh_summary(fixture.run_mut("target", "rv"));
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "existing_coverage_and_assertions");
        let details = value["checks"]["existing_coverage_and_assertions"]["details"].to_string();
        assert!(details.contains("TFAIL 1 -> 2"), "{details}");

        let mut fixture = Fixture::new();
        for variant in ["baseline", "target"] {
            let attempt = attempt_mut(&mut fixture, variant, "rv", "musl", "base_a.sh");
            attempt.exit = Some(1);
            attempt.assertions.insert("TFAIL".into(), vec![8]);
        }
        refresh_summary(fixture.run_mut("baseline", "rv"));
        refresh_summary(fixture.run_mut("target", "rv"));
        let value = evaluate(&fixture.input()).unwrap();
        assert!(
            check_passed(&value, "existing_coverage_and_assertions"),
            "{}",
            value["checks"]["existing_coverage_and_assertions"]
        );
    }

    #[test]
    fn following_groups_require_ordered_boundaries_and_unixbench_evidence() {
        let fixture = Fixture::new();
        let path = fixture.log_path("baseline", "rv");
        let log = default_log(&fixture.baseline_manifest)
            .replace("#### OS COMP TEST GROUP END ltp-glibc ####\n", "");
        fs::write(&path, log).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "following_groups");

        let fixture = Fixture::new();
        let path = fixture.log_path("target", "la");
        let lmbench = "#### OS COMP TEST GROUP START lmbench-musl ####\n#### OS COMP TEST GROUP \
                       END lmbench-musl ####\n#### OS COMP TEST GROUP START lmbench-glibc \
                       ####\n#### OS COMP TEST GROUP END lmbench-glibc ####\n";
        let reversed = "#### OS COMP TEST GROUP START lmbench-glibc ####\n#### OS COMP TEST GROUP \
                        END lmbench-glibc ####\n#### OS COMP TEST GROUP START lmbench-musl \
                        ####\n#### OS COMP TEST GROUP END lmbench-musl ####\n";
        let log = default_log(&fixture.target_manifest).replace(lmbench, reversed);
        fs::write(&path, log).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "following_groups");

        let mut fixture = Fixture::new();
        fixture.run_mut("baseline", "la").summary["unixbench"]["musl"] = json!([]);
        let value = evaluate(&fixture.input()).unwrap();
        assert!(
            check_passed(&value, "following_groups"),
            "measurement line should serve as fallback"
        );
        let path = fixture.log_path("baseline", "la");
        let log = default_log(&fixture.baseline_manifest)
            .lines()
            .filter(|line| !line.starts_with("Unixbench "))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&path, log).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "following_groups");
    }

    #[test]
    fn total_and_ltp_time_parses_timelines_and_rejects_missing_or_nonpositive_values() {
        let fixture = Fixture::new();
        fs::write(fixture.timeline_path("baseline", "rv"), "").unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "total_and_ltp_time");
        assert!(value["measurements"]["baseline"]["rv"]["total_s"].is_null());
        assert!(value["measurements"]["baseline"]["rv"]["ltp_s"].is_null());

        let fixture = Fixture::new();
        fs::write(
            fixture.timeline_path("target", "la"),
            "0.000 boot\n10.000 #### OS COMP TEST GROUP START ltp-musl ####\n50.000 done\n",
        )
        .unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "total_and_ltp_time");
        assert_eq!(
            value["measurements"]["target"]["la"]["total_s"].as_f64(),
            Some(50.0)
        );
        assert!(value["measurements"]["target"]["la"]["ltp_s"].is_null());

        let fixture = Fixture::new();
        fs::write(
            fixture.timeline_path("target", "rv"),
            "20.000 #### OS COMP TEST GROUP START ltp-musl ####\n10.000 #### OS COMP TEST GROUP \
             END ltp-glibc ####\n30.000 done\n",
        )
        .unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "total_and_ltp_time");
        assert_eq!(
            value["measurements"]["target"]["rv"]["ltp_s"].as_f64(),
            Some(-10.0)
        );

        let fixture = Fixture::new();
        fs::write(
            fixture.timeline_path("baseline", "rv"),
            "0.000 boot\n10.000 #### OS COMP TEST GROUP START ltp-musl ####\n40.000 #### OS COMP \
             TEST GROUP END ltp-glibc ####\nNaN done\n",
        )
        .unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "total_and_ltp_time");
        assert!(value["measurements"]["baseline"]["rv"]["total_s"].is_null());

        let fixture = Fixture::new();
        fs::remove_file(fixture.timeline_path("baseline", "la")).unwrap();
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "total_and_ltp_time");
    }

    #[test]
    fn confirmed_budget_reports_unknown_untrusted_invalid_and_exceeded_margins() {
        let mut fixture = Fixture::new();
        fixture.budget = None;
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "confirmed_budget_margin");
        assert!(
            value["blockers"]
                .as_array()
                .unwrap()
                .contains(&json!("budget_unknown"))
        );
        assert_eq!(
            value["measurements"]["baseline"]["rv"]["total_s"].as_f64(),
            Some(100.0)
        );
        assert_eq!(
            value["measurements"]["baseline"]["rv"]["ltp_s"].as_f64(),
            Some(30.0)
        );

        let mut fixture = Fixture::new();
        fixture.budget_trusted = false;
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "confirmed_budget_margin");
        assert!(
            value["blockers"]
                .as_array()
                .unwrap()
                .contains(&json!("untrusted_budget_input"))
        );
        let details = value["checks"]["confirmed_budget_margin"]["details"]
            .as_array()
            .unwrap();
        let entry = details
            .iter()
            .find(|entry| entry["variant"] == "baseline" && entry["arch"] == "rv")
            .unwrap();
        assert_eq!(entry["total_remaining_s"].as_f64(), Some(90.0));
        assert_eq!(entry["violations"], json!([]));

        assert_fails_after("confirmed_budget_margin", |fixture| {
            fixture.budget.as_mut().unwrap()["policy"]["version"] = json!(2);
        });
        assert_fails_after("confirmed_budget_margin", |fixture| {
            fixture.budget.as_mut().unwrap()["policy"]["profile"] = json!("other");
        });
        assert_fails_after("confirmed_budget_margin", |fixture| {
            fixture.budget.as_mut().unwrap()["policy"]["ltp_time_limit_s"] = json!(0.0);
        });
        assert_fails_after("confirmed_budget_margin", |fixture| {
            fixture.budget.as_mut().unwrap()["policy"]["safety_margin_s"] = json!(-1.0);
        });
        assert_fails_after("confirmed_budget_margin", |fixture| {
            fixture.budget.as_mut().unwrap()["policy"]["approved_by"] = json!("");
        });
        assert_fails_after("confirmed_budget_margin", |fixture| {
            fixture.budget.as_mut().unwrap()["sha256"] = json!("bad");
        });

        let mut fixture = Fixture::new();
        fixture.budget.as_mut().unwrap()["policy"]["total_time_limit_s"] = json!(50.0);
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "confirmed_budget_margin");
        let details = value["checks"]["confirmed_budget_margin"]["details"]
            .as_array()
            .unwrap();
        let entry = details
            .iter()
            .find(|entry| entry["variant"] == "baseline" && entry["arch"] == "rv")
            .unwrap();
        assert_eq!(entry["total_remaining_s"].as_f64(), Some(-60.0));
        assert!(
            entry["violations"]
                .as_array()
                .unwrap()
                .contains(&json!("total_limit_exceeded"))
        );

        let mut fixture = Fixture::new();
        fixture.budget.as_mut().unwrap()["policy"]["ltp_time_limit_s"] = json!(30.0);
        let value = evaluate(&fixture.input()).unwrap();
        assert_failed(&value, "confirmed_budget_margin");
        let details = value["checks"]["confirmed_budget_margin"]["details"]
            .as_array()
            .unwrap();
        let entry = details
            .iter()
            .find(|entry| entry["variant"] == "target" && entry["arch"] == "la")
            .unwrap();
        assert_eq!(entry["ltp_remaining_s"].as_f64(), Some(-10.0));
        assert!(
            entry["violations"]
                .as_array()
                .unwrap()
                .contains(&json!("ltp_limit_exceeded"))
        );
    }

    #[test]
    fn missing_runs_and_logs_fail_closed_without_panicking() {
        let mut fixture = Fixture::new();
        fixture.runs.remove(&key("target", "la"));
        let value = evaluate(&fixture.input()).unwrap();
        assert_eq!(value["verified"], false);
        assert!(!check_passed(&value, "isolated_timing"));
        assert!(!check_passed(&value, "matched_build_inputs"));
        assert!(!check_passed(&value, "snapshot"));
        assert!(!check_passed(&value, "loaded_elf"));
        assert!(!check_passed(&value, "embedded_manifest"));
        assert!(!check_passed(&value, "full_prefix_and_disk_order"));
        assert!(!check_passed(&value, "unique_status"));
        assert!(!check_passed(&value, "strict_additions"));
        assert!(!check_passed(&value, "cleanup"));
        assert!(!check_passed(&value, "existing_coverage_and_assertions"));
        assert!(!check_passed(&value, "following_groups"));
        assert!(!check_passed(&value, "total_and_ltp_time"));
        assert!(value["measurements"]["target"]["la"]["total_s"].is_null());
        assert!(value["measurements"]["target"]["la"]["ltp_s"].is_null());
    }
}
