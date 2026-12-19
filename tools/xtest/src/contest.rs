use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    campaign::publish,
    contest_policy::{self, BudgetInput},
    contest_serial::{self, ComparisonInput},
    import,
    lifecycle::{self, InvocationSpec, RunSpec},
    query,
    store::{RULES, Store},
};

const LIST: &str = "runner/contest.txt";
const SERIAL_ORDER: [(&str, &str); 4] = [
    ("baseline", "rv"),
    ("target", "rv"),
    ("baseline", "la"),
    ("target", "la"),
];
const REQUIRED_CHECKS: [&str; 13] = [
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
const SERIAL_BLOCKERS: [&str; 5] = [
    "environment_unverified",
    "serial_baseline_unverified",
    "serial_target_unverified",
    "existing_case_regressions_unchecked",
    "following_groups_unverified",
];

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Subcommand)]
pub enum Action {
    #[command(about = "Preview named additions against a local Git revision")]
    Plan {
        #[arg(long)]
        rev: String,
        #[arg(long = "case", required = true)]
        cases: Vec<String>,
        #[arg(long)]
        budget: Option<PathBuf>,
        #[arg(long = "confirm-budget")]
        confirm_budget: Option<String>,
    },
    #[command(about = "Run serial baseline/target comparisons for a plan")]
    Compare {
        plan_id: String,
        #[arg(long)]
        budget: Option<PathBuf>,
        #[arg(long = "confirm-budget")]
        confirm_budget: Option<String>,
        #[arg(long)]
        output: PathBuf,
    },
    #[command(about = "Recompute a plan and verify serial admission evidence")]
    Verify {
        plan_id: String,
        #[arg(long)]
        budget: Option<PathBuf>,
        #[arg(long = "confirm-budget")]
        confirm_budget: Option<String>,
        #[arg(long = "serial-report")]
        serial_report: Option<PathBuf>,
    },
    #[command(about = "Preview or atomically apply a verified manifest write")]
    Apply {
        plan_id: String,
        #[arg(long)]
        budget: Option<PathBuf>,
        #[arg(long = "confirm-budget")]
        confirm_budget: Option<String>,
        #[arg(long = "serial-report")]
        serial_report: Option<PathBuf>,
        #[arg(long)]
        write: bool,
    },
}

fn git(args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(["--no-optional-locks", "--no-replace-objects"])
        .args(args)
        .output()?;
    ensure!(
        out.status.success(),
        "git {}: {}",
        args[0],
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(out.stdout)
}

fn resolve(expr: &str) -> Result<String> {
    let bytes = git(&["rev-parse", "--verify", "--end-of-options", expr])?;
    Ok(String::from_utf8(bytes)?.trim_end().to_owned())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn check_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c)),
        "invalid contest filename: {name:?}"
    );
    Ok(())
}

struct Preview {
    id: String,
    binding: Value,
    diff: String,
    baseline: String,
    target: String,
}

fn environment_binding(root: &Path) -> Result<Value> {
    let image = lifecycle::container_image(root)?;
    let id = lifecycle::container_id(&image).context("cannot identify container image")?;
    let toolchain = fs::read_to_string(root.join("rust-toolchain.toml"))?;
    let regex = regex::Regex::new(r#"(?m)^channel = "([^"]+)""#)?;
    let channel = &regex
        .captures(&toolchain)
        .context("missing toolchain channel")?[1];
    Ok(json!({
        "profile": "contest",
        "container_image": image,
        "container_id": id,
        "toolchain": channel,
    }))
}

fn preview(
    sha: &str,
    tree: &str,
    base: &str,
    cases: &[String],
    confirmed_budget: Option<&Value>,
    environment: &Value,
) -> Result<Preview> {
    ensure!(
        base.ends_with('\n') && !base.contains('\r'),
        "{LIST}: expected LF-terminated lines"
    );
    let mut names = BTreeSet::new();
    for (i, name) in base.lines().enumerate() {
        check_name(name)?;
        ensure!(
            names.last().is_none_or(|prev| *prev < name),
            "{LIST}:{}: not strictly sorted",
            i + 1
        );
        names.insert(name);
    }
    let before = names.len();
    let additions: BTreeSet<_> = cases.iter().map(String::as_str).collect();
    ensure!(!additions.is_empty(), "empty candidate set");
    for &name in &additions {
        check_name(name)?;
        ensure!(names.insert(name), "already included in {LIST}: {name}");
    }

    let mut target = String::new();
    let mut diff = format!("--- a/{LIST}\n+++ b/{LIST}\n");
    let mut old_line = 0;
    let mut lines = names.iter().copied().enumerate().peekable();
    while let Some((i, name)) = lines.next() {
        target.push_str(name);
        target.push('\n');
        if !additions.contains(name) {
            old_line += 1;
            continue;
        }
        let mut hunk = format!("+{name}\n");
        let mut count = 1;
        while let Some((_, next)) = lines.next_if(|(_, n)| additions.contains(n)) {
            target.push_str(next);
            target.push('\n');
            hunk.push_str(&format!("+{next}\n"));
            count += 1;
        }
        diff.push_str(&format!("@@ -{old_line},0 +{},{count} @@\n{hunk}", i + 1));
    }
    let binding = json!({
        "version": 1, "rules": RULES, "commit": sha, "tree": tree,
        "profile": "contest", "execution_order": "runner_disk_order",
        "baseline_sha256": digest(base.as_bytes()), "baseline_count": before,
        "target_sha256": digest(target.as_bytes()), "target_count": names.len(),
        "cases": additions, "confirmed_budget": confirmed_budget, "environment": environment,
    });
    let checksum = digest(&serde_json::to_vec(&binding)?);
    let cases = additions.into_iter().collect::<Vec<_>>().join(",");
    let id = format!("v1:{sha}:{cases}:{checksum}");
    Ok(Preview {
        id,
        binding,
        diff,
        baseline: base.into(),
        target,
    })
}

fn decode(id: &str) -> Result<(String, Vec<String>)> {
    let parts: Vec<_> = id.split(':').collect();
    let ["v1", sha, cases, checksum] = parts.as_slice() else {
        anyhow::bail!("invalid plan id");
    };
    ensure!(
        matches!(sha.len(), 40 | 64)
            && checksum.len() == 64
            && sha
                .bytes()
                .chain(checksum.bytes())
                .all(|b| b.is_ascii_hexdigit()),
        "invalid plan digest or commit"
    );
    Ok((
        sha.to_string(),
        cases.split(',').map(str::to_owned).collect(),
    ))
}

struct Worktree {
    root: PathBuf,
    head: String,
    manifest_sha256: Option<String>,
    clean: bool,
    regular_manifest: bool,
}

fn worktree(root: PathBuf) -> Result<Worktree> {
    let head = resolve("HEAD^{commit}")?;
    let manifest = root.join(LIST);
    let (manifest_sha256, regular_manifest) = match manifest.symlink_metadata() {
        Ok(meta) if meta.is_file() => (Some(digest(&fs::read(&manifest)?)), true),
        Ok(_) => (None, false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (None, false),
        Err(error) => return Err(error.into()),
    };
    let status = git(&[
        "status",
        "--porcelain=v1",
        "--untracked-files=normal",
        "--ignore-submodules=none",
    ])?;
    Ok(Worktree {
        root,
        head,
        manifest_sha256,
        clean: status.is_empty(),
        regular_manifest,
    })
}

fn repo_root() -> Result<PathBuf> {
    let root = String::from_utf8(git(&["rev-parse", "--show-toplevel"])?)?;
    Ok(PathBuf::from(root.trim_end_matches('\n')))
}

fn load_plan(
    rev: &str,
    cases: &[String],
    budget_path: Option<&Path>,
    confirm_budget: Option<&str>,
) -> Result<(Preview, Option<BudgetInput>, Worktree)> {
    let budget_input = contest_policy::inspect(budget_path, confirm_budget)?;
    let confirmed = contest_policy::confirmed_binding(budget_input.as_ref());
    let sha = resolve(&format!("{rev}^{{commit}}"))?;
    let tree = resolve(&format!("{sha}^{{tree}}"))?;
    let base = String::from_utf8(git(&["cat-file", "blob", &format!("{sha}:{LIST}")])?)?;
    let root = repo_root()?;
    let environment = environment_binding(&root)?;
    let plan = preview(&sha, &tree, &base, cases, confirmed.as_ref(), &environment)?;
    let state = worktree(root)?;
    Ok((plan, budget_input, state))
}

fn dedup_append(target: &mut Vec<String>, items: impl IntoIterator<Item = String>) {
    for item in items {
        if !target.contains(&item) {
            target.push(item);
        }
    }
}

fn budget_blockers(input: Option<&BudgetInput>) -> Vec<String> {
    match input {
        None => vec!["budget_unknown".into()],
        Some(input) if !input.trusted => vec!["untrusted_budget_input".into()],
        Some(_) => Vec::new(),
    }
}

fn worktree_blockers(state: &Worktree, plan: &Preview) -> Vec<String> {
    let mut blockers = Vec::new();
    if state.head != plan.binding["commit"] {
        blockers.push("worktree_head_mismatch".into());
    }
    if state.manifest_sha256.as_deref() != plan.binding["baseline_sha256"].as_str() {
        blockers.push("worktree_manifest_mismatch".into());
    }
    if !state.clean {
        blockers.push("worktree_changes".into());
    }
    blockers
}

fn manifest_patch(baseline: &str, target: &str, additions: &Value) -> Result<String> {
    let added: BTreeSet<&str> = additions
        .as_array()
        .context("plan cases missing")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let old = baseline.lines().collect::<Vec<_>>();
    let new = target.lines().collect::<Vec<_>>();
    let mut body = String::new();
    for line in &new {
        if added.contains(line) {
            body.push('+');
        } else {
            body.push(' ');
        }
        body.push_str(line);
        body.push('\n');
    }
    let old_start = if old.is_empty() { 0 } else { 1 };
    Ok(format!(
        "--- a/{LIST}\n+++ b/{LIST}\n@@ -{old_start},{} +1,{} @@\n{body}",
        old.len(),
        new.len()
    ))
}

fn find_run_directory(stage: &Path) -> Result<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(stage)? {
        let path = entry?.path();
        if path.is_dir() && path.join("manifest.json").is_file() {
            found.push(path);
        }
    }
    ensure!(
        found.len() == 1,
        "expected one run directory under {}",
        stage.display()
    );
    Ok(found.remove(0))
}

fn run_comparison(
    root: &Path,
    plan: &Preview,
    plan_id: &str,
    budget_input: Option<&BudgetInput>,
    output: &Path,
) -> Result<Value> {
    let serial_id = lifecycle::uuid_hex()?;
    let root = root.to_path_buf();
    run_comparison_with(plan, plan_id, budget_input, output, move |spec, stage| {
        lifecycle::execute_in_quiet(
            &root,
            spec,
            None,
            Some(serial_id.clone()),
            stage.to_path_buf(),
        )
    })
}

fn run_comparison_with<F>(
    plan: &Preview,
    plan_id: &str,
    budget_input: Option<&BudgetInput>,
    output: &Path,
    mut runner: F,
) -> Result<Value>
where
    F: FnMut(&RunSpec, &Path) -> Result<i32>,
{
    ensure!(
        !output.exists(),
        "output directory already exists: {}",
        output.display()
    );
    if let Some(parent) = output.parent().filter(|path| !path.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(output)?;
    let output = output.canonicalize()?;
    let patch = output.join("manifest.patch");
    fs::write(
        &patch,
        manifest_patch(&plan.baseline, &plan.target, &plan.binding["cases"])?,
    )?;
    let mut runs = BTreeMap::new();
    let mut errors = Vec::new();
    let stage_id = lifecycle::uuid_hex()?;
    for (variant, arch) in SERIAL_ORDER {
        let stage = output.join(format!("{stage_id}-{variant}-{arch}"));
        let spec = RunSpec {
            mode: "full".into(),
            invocations: vec![InvocationSpec {
                arch: arch.into(),
                libc: None,
                cases: Vec::new(),
            }],
            inputs: Vec::new(),
            patches: if variant == "target" {
                vec![patch.clone()]
            } else {
                Vec::new()
            },
            timeout: None,
            profile: Some("contest".into()),
            timing_exclusive: true,
        };
        let result = runner(&spec, &stage);
        match result {
            Ok(0) => {
                match find_run_directory(&stage).and_then(|directory| import::load(&directory)) {
                    Ok(run) => {
                        runs.insert((variant.to_owned(), arch.to_owned()), run);
                    }
                    Err(error) => {
                        errors.push(format!("{variant}/{arch}: {error:#}"));
                        break;
                    }
                }
            }
            Ok(code) => {
                errors.push(format!("{variant}/{arch}: execution exited {code}"));
                break;
            }
            Err(error) => {
                errors.push(format!("{variant}/{arch}: {error:#}"));
                break;
            }
        }
    }
    let baseline_manifest = plan.baseline.lines().map(str::to_owned).collect::<Vec<_>>();
    let target_manifest = plan.target.lines().map(str::to_owned).collect::<Vec<_>>();
    let input = ComparisonInput {
        plan_id: plan_id.into(),
        plan: plan.binding.clone(),
        baseline_manifest,
        target_manifest,
        runs,
        order: SERIAL_ORDER
            .iter()
            .map(|(variant, arch)| ((*variant).into(), (*arch).into()))
            .collect(),
        budget: contest_policy::confirmed_binding(budget_input),
        budget_trusted: budget_input.is_some_and(|input| input.trusted),
    };
    let mut report = contest_serial::evaluate(&input)?;
    if !errors.is_empty() {
        report["verified"] = json!(false);
        if let Some(blockers) = report["blockers"].as_array_mut()
            && !blockers.iter().any(|item| item == "execution_failed")
        {
            blockers.push(json!("execution_failed"));
        }
    }
    report["execution_errors"] = json!(errors);
    report["target_patch_sha256"] = json!(digest(&fs::read(&patch)?));
    let report_path = output.join("contest-report.json");
    publish(&report_path, &report)?;
    Ok(report)
}

fn report_blockers(
    report: &Value,
    plan: &Preview,
    plan_id: &str,
    budget_input: Option<&BudgetInput>,
) -> Vec<String> {
    let mut blockers = budget_blockers(budget_input);
    if report["schema_version"] != 1 {
        blockers.push("serial_report_malformed".into());
    }
    if report["plan_id"].as_str() != Some(plan_id) {
        blockers.push("serial_report_plan_mismatch".into());
    }
    if report["plan"] != plan.binding {
        blockers.push("serial_report_binding_mismatch".into());
    }
    if let Some(expected_budget) = contest_policy::confirmed_binding(budget_input)
        && report["budget"] != expected_budget
    {
        blockers.push("serial_report_budget_mismatch".into());
    }
    if let Some(list) = report["blockers"].as_array() {
        for item in list {
            if let Some(name) = item.as_str()
                && !blockers.iter().any(|existing| existing == name)
            {
                blockers.push(name.into());
            }
        }
    } else {
        blockers.push("serial_report_malformed".into());
    }
    let checks = report["checks"].as_object();
    if checks.is_none() {
        blockers.push("serial_report_malformed".into());
    }
    let mut checks_ok = true;
    for name in REQUIRED_CHECKS {
        if !checks
            .and_then(|map| map.get(name))
            .and_then(|check| check["passed"].as_bool())
            .unwrap_or(false)
        {
            checks_ok = false;
            let blocker = format!("serial_check_failed_{name}");
            if !blockers.iter().any(|item| item == &blocker) {
                blockers.push(blocker);
            }
        }
    }
    if report["execution_errors"]
        .as_array()
        .is_some_and(|errors| !errors.is_empty())
    {
        blockers.push("execution_failed".into());
    }
    if report["verified"] != true
        || !checks_ok
        || !report["blockers"].as_array().is_some_and(Vec::is_empty)
    {
        blockers.push("serial_verification_failed".into());
    }
    let mut seen = BTreeSet::new();
    if let Some(entries) = report["runs"].as_array() {
        for entry in entries {
            let Some(variant) = entry["variant"].as_str() else {
                blockers.push("serial_evidence_malformed".into());
                continue;
            };
            let Some(arch) = entry["arch"].as_str() else {
                blockers.push("serial_evidence_malformed".into());
                continue;
            };
            if !seen.insert((variant.to_owned(), arch.to_owned())) {
                blockers.push("serial_evidence_duplicate".into());
                continue;
            }
            let Some(directory) = entry["directory"].as_str() else {
                blockers.push("serial_evidence_malformed".into());
                continue;
            };
            match import::load(Path::new(directory)) {
                Ok(run) => {
                    if run.id != entry["run_id"].as_str().unwrap_or_default()
                        || run.fingerprint != entry["fingerprint"].as_str().unwrap_or_default()
                        || run.tree.as_deref() != entry["source_tree"].as_str()
                        || run.revision.as_deref() != entry["revision"].as_str()
                    {
                        blockers.push("serial_evidence_conflict".into());
                    }
                }
                Err(_) => blockers.push("serial_evidence_missing".into()),
            }
        }
    } else {
        blockers.push("serial_report_malformed".into());
    }
    if seen.len() != SERIAL_ORDER.len() {
        blockers.push("serial_evidence_incomplete".into());
    }
    let mut unique = Vec::new();
    dedup_append(&mut unique, blockers);
    unique
}

fn load_serial_report(path: Option<&Path>) -> Result<Option<Value>> {
    match path {
        None => Ok(None),
        Some(path) => Ok(Some(serde_json::from_slice(
            &fs::read(path).with_context(|| path.display().to_string())?,
        )?)),
    }
}

fn atomic_replace_manifest(root: &Path, baseline: &[u8], target: &[u8]) -> Result<()> {
    let path = root.join(LIST);
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && !meta.file_type().is_symlink(),
        "{LIST} must be a regular file"
    );
    let current = fs::read(&path)?;
    ensure!(
        digest(&current) == digest(baseline),
        "worktree manifest changed before write"
    );
    let parent = path.parent().context("manifest has no parent")?;
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(
        ".{}.{}.{}.tmp",
        LIST.rsplit('/').next().unwrap_or("contest.txt"),
        std::process::id(),
        seq
    ));
    let write = (|| -> Result<()> {
        let mut file = File::create_new(&tmp)?;
        file.write_all(target)?;
        file.sync_all()?;
        let current = fs::read(&path)?;
        ensure!(
            digest(&current) == digest(baseline),
            "worktree manifest changed during write"
        );
        fs::rename(&tmp, &path)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if write.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write
}

pub async fn execute(action: Action, db: &mut Store) -> Result<Value> {
    match action {
        Action::Plan {
            rev,
            cases,
            budget,
            confirm_budget,
        } => {
            let (plan, budget_input, state) =
                load_plan(&rev, &cases, budget.as_deref(), confirm_budget.as_deref())?;
            let checks = {
                let runs = db
                    .named_for(&cases, plan.binding["tree"].as_str().unwrap_or_default())
                    .await?;
                query::selected(
                    &runs,
                    plan.binding["commit"].as_str().unwrap_or_default(),
                    &cases,
                )?
            };
            let mut blockers = worktree_blockers(&state, &plan);
            dedup_append(&mut blockers, budget_blockers(budget_input.as_ref()));
            dedup_append(&mut blockers, SERIAL_BLOCKERS.map(str::to_owned));
            Ok(json!({
                "schema_version": 1, "action": "plan", "plan_id": plan.id,
                "preview_only": true, "verified": false, "written": false,
                "gate_failed": false, "blockers": blockers,
                "plan": plan.binding, "candidate_checks": checks,
                "worktree": {"head": state.head, "manifest_sha256": state.manifest_sha256},
                "budget_input": budget_input, "diff": plan.diff,
                "target_manifest": plan.target,
                "required_comparisons": {
                    "serial_architectures": ["rv", "la"], "libcs": ["musl", "glibc"],
                    "profiles": ["contest"], "variants": ["baseline", "target"],
                    "checks": REQUIRED_CHECKS,
                }
            }))
        }
        Action::Compare {
            plan_id,
            budget,
            confirm_budget,
            output,
        } => {
            ensure!(!plan_id.is_empty(), "invalid plan id");
            let (sha, cases) = decode(&plan_id)?;
            let (plan, budget_input, state) =
                load_plan(&sha, &cases, budget.as_deref(), confirm_budget.as_deref())?;
            ensure!(
                plan.id == plan_id,
                "plan mismatch: regenerate from reviewed inputs"
            );
            ensure!(
                state.head == plan.binding["commit"],
                "worktree head does not match plan"
            );
            ensure!(
                state.manifest_sha256.as_deref() == plan.binding["baseline_sha256"].as_str(),
                "worktree manifest does not match plan"
            );
            ensure!(state.clean, "worktree has uncommitted changes");
            let report =
                run_comparison(&state.root, &plan, &plan_id, budget_input.as_ref(), &output)?;
            let report_path = output.canonicalize()?.join("contest-report.json");
            let mut result = report.clone();
            result["action"] = json!("compare");
            result["plan_id"] = json!(plan.id);
            result["plan"] = plan.binding;
            result["preview_only"] = json!(false);
            result["written"] = json!(false);
            result["gate_failed"] = json!(report["verified"] != true);
            result["diff"] = json!(plan.diff);
            result["budget_input"] = json!(budget_input);
            result["serial_report"] = json!(report_path);
            Ok(result)
        }
        Action::Verify {
            plan_id,
            budget,
            confirm_budget,
            serial_report,
        } => {
            ensure!(!plan_id.is_empty(), "invalid plan id");
            let (sha, cases) = decode(&plan_id)?;
            let (plan, budget_input, state) =
                load_plan(&sha, &cases, budget.as_deref(), confirm_budget.as_deref())?;
            ensure!(
                plan.id == plan_id,
                "plan mismatch: regenerate from reviewed inputs"
            );
            let checks = {
                let runs = db
                    .named_for(&cases, plan.binding["tree"].as_str().unwrap_or_default())
                    .await?;
                query::selected(
                    &runs,
                    plan.binding["commit"].as_str().unwrap_or_default(),
                    &cases,
                )?
            };
            let mut blockers = worktree_blockers(&state, &plan);
            dedup_append(&mut blockers, budget_blockers(budget_input.as_ref()));
            match load_serial_report(serial_report.as_deref())? {
                Some(report) => dedup_append(
                    &mut blockers,
                    report_blockers(&report, &plan, &plan_id, budget_input.as_ref()),
                ),
                None => dedup_append(&mut blockers, SERIAL_BLOCKERS.map(str::to_owned)),
            }
            let verified = blockers.is_empty();
            Ok(json!({
                "schema_version": 1, "action": "verify", "plan_id": plan.id,
                "preview_only": true, "verified": verified, "written": false,
                "gate_failed": !verified, "blockers": blockers,
                "plan": plan.binding, "candidate_checks": checks,
                "worktree": {"head": state.head, "manifest_sha256": state.manifest_sha256},
                "budget_input": budget_input, "diff": plan.diff,
                "target_manifest": plan.target,
                "required_comparisons": {
                    "serial_architectures": ["rv", "la"], "libcs": ["musl", "glibc"],
                    "profiles": ["contest"], "variants": ["baseline", "target"],
                    "checks": REQUIRED_CHECKS,
                }
            }))
        }
        Action::Apply {
            plan_id,
            budget,
            confirm_budget,
            serial_report,
            write,
        } => {
            ensure!(!plan_id.is_empty(), "invalid plan id");
            let (sha, cases) = decode(&plan_id)?;
            let (plan, budget_input, state) =
                load_plan(&sha, &cases, budget.as_deref(), confirm_budget.as_deref())?;
            ensure!(
                plan.id == plan_id,
                "plan mismatch: regenerate from reviewed inputs"
            );
            let checks = {
                let runs = db
                    .named_for(&cases, plan.binding["tree"].as_str().unwrap_or_default())
                    .await?;
                query::selected(
                    &runs,
                    plan.binding["commit"].as_str().unwrap_or_default(),
                    &cases,
                )?
            };
            let mut blockers = worktree_blockers(&state, &plan);
            dedup_append(&mut blockers, budget_blockers(budget_input.as_ref()));
            match load_serial_report(serial_report.as_deref())? {
                Some(report) => dedup_append(
                    &mut blockers,
                    report_blockers(&report, &plan, &plan_id, budget_input.as_ref()),
                ),
                None => dedup_append(&mut blockers, SERIAL_BLOCKERS.map(str::to_owned)),
            }
            let mut verified = blockers.is_empty();
            let mut written = false;
            if write && verified {
                let current = worktree(state.root.clone())?;
                ensure!(
                    current.head == plan.binding["commit"],
                    "worktree head changed before write"
                );
                ensure!(current.clean, "worktree changed before write");
                ensure!(
                    current.regular_manifest,
                    "{LIST} must remain a regular file"
                );
                atomic_replace_manifest(
                    &current.root,
                    plan.baseline.as_bytes(),
                    plan.target.as_bytes(),
                )?;
                written = true;
                verified = true;
            } else if write {
                verified = false;
            }
            Ok(json!({
                "schema_version": 1, "action": "apply", "plan_id": plan.id,
                "preview_only": !write, "verified": verified, "written": written,
                "gate_failed": write && !written, "blockers": blockers,
                "plan": plan.binding, "candidate_checks": checks,
                "worktree": {"head": state.head, "manifest_sha256": state.manifest_sha256},
                "budget_input": budget_input, "diff": plan.diff,
                "target_manifest": plan.target,
                "written_sha256": written.then(|| digest(plan.target.as_bytes())),
                "required_comparisons": {
                    "serial_architectures": ["rv", "la"], "libcs": ["musl", "glibc"],
                    "profiles": ["contest"], "variants": ["baseline", "target"],
                    "checks": REQUIRED_CHECKS,
                }
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Run;

    #[test]
    fn sorted_insertions_preserve_names_and_bind_exact_bytes() -> Result<()> {
        let sha = "1".repeat(40);
        let cases = ["z.sh", "B_64", "A", "A", "b"].map(String::from);
        let env = json!({"profile":"contest"});
        let plan = preview(&sha, "tree", "a\nc\n", &cases, None, &env)?;
        assert_eq!(plan.target, "A\nB_64\na\nb\nc\nz.sh\n");
        assert_eq!(
            plan.binding["target_sha256"],
            digest(plan.target.as_bytes())
        );
        assert_eq!(
            plan.diff,
            "--- a/runner/contest.txt\n+++ b/runner/contest.txt\n@@ -0,0 +1,2 @@\n+A\n+B_64\n@@ \
             -1,0 +4,1 @@\n+b\n@@ -2,0 +6,1 @@\n+z.sh\n"
        );
        let (commit, canonical) = decode(&plan.id)?;
        assert_eq!(
            preview(&commit, "tree", "a\nc\n", &canonical, None, &env)?.id,
            plan.id
        );
        assert_ne!(
            preview(&sha, "other", "a\nc\n", &cases, None, &env)?.id,
            plan.id
        );
        assert_ne!(
            preview(&sha, "tree", "a\nd\n", &cases, None, &env)?.id,
            plan.id
        );
        assert_ne!(
            preview(&sha, "tree", "a\nc\n", &cases[..3], None, &env)?.id,
            plan.id
        );
        Ok(())
    }

    #[test]
    fn malformed_or_already_included_inputs_do_not_get_silently_repaired() {
        let env = json!({});
        for name in ["", ".hidden", "../path", "foo\nbar", "a,b", "a"] {
            assert!(preview("sha", "tree", "a\n", &[name.into()], None, &env).is_err());
        }
        for base in ["z\na\n", "a\na\n", "a\r\n", "a", "a\n\n"] {
            assert!(preview("sha", "tree", base, &["b".into()], None, &env).is_err());
        }
    }

    #[test]
    fn manifest_patch_applies_baseline_to_target_bytes() -> Result<()> {
        let cases = ["b".to_string(), "d".to_string()];
        let env = json!({});
        let plan = preview("sha", "tree", "a\nc\n", &cases, None, &env)?;
        let patch = manifest_patch(&plan.baseline, &plan.target, &plan.binding["cases"])?;
        assert!(patch.contains("@@ -1,2 +1,4 @@\n a\n+b\n c\n+d\n"));
        let root = tempfile::tempdir()?;
        let path = root.path().join(LIST);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, plan.baseline.as_bytes())?;
        let status = Command::new("git")
            .current_dir(root.path())
            .args(["apply", "--check", "-"])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                child.stdin.take().unwrap().write_all(patch.as_bytes())?;
                child.wait()
            })?;
        assert!(status.success());
        Ok(())
    }

    fn synthetic_run(root: &Path, id: &str, tree: &str) -> Result<Run> {
        let dir = root.join(id);
        fs::create_dir_all(&dir)?;
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec(&json!({
                "run_id": id,
                "arch": "rv",
                "mode": "guest",
                "revision": "rev-1",
                "source_tree": tree,
                "source_verified": true,
                "expected": {},
            }))?,
        )?;
        fs::write(
            dir.join("summary.json"),
            serde_json::to_vec(&json!({"mode": "guest", "complete": true}))?,
        )?;
        fs::write(dir.join("rv.log"), b"")?;
        import::load(&dir)
    }

    fn passing_report(
        root: &Path,
        plan_id: &str,
        plan: &Preview,
        budget_input: &BudgetInput,
    ) -> Result<Value> {
        let budget = contest_policy::confirmed_binding(Some(budget_input)).unwrap();
        let mut runs = Vec::new();
        for (variant, arch) in SERIAL_ORDER {
            let tree = format!("tree-{variant}-{arch}");
            let run = synthetic_run(root, &format!("{variant}-{arch}"), &tree)?;
            runs.push(json!({
                "variant": variant, "arch": arch,
                "run_id": run.id, "directory": run.directory,
                "fingerprint": run.fingerprint, "source_tree": run.tree,
                "revision": run.revision,
            }));
        }
        Ok(json!({
            "schema_version": 1,
            "plan_id": plan_id,
            "plan": plan.binding,
            "budget": budget,
            "runs": runs,
            "checks": REQUIRED_CHECKS
                .iter()
                .map(|name| ((*name).to_string(), json!({"passed": true, "details": []})))
                .collect::<serde_json::Map<String, Value>>(),
            "blockers": [],
            "verified": true,
        }))
    }

    fn synthetic_budget() -> BudgetInput {
        let policy = json!({
            "version": 1, "profile": "contest",
            "total_time_limit_s": 3600, "ltp_time_limit_s": 1800,
            "safety_margin_s": 60, "approved_by": "reviewer",
        });
        BudgetInput {
            path: "budget.json".into(),
            sha256: "a".repeat(64),
            trusted: true,
            policy: Some(policy),
            errors: Vec::new(),
        }
    }

    #[test]
    fn serial_loop_runs_in_order_and_stops_on_first_failure() -> Result<()> {
        let root = tempfile::tempdir()?;
        let output = root.path().join("serial");
        let plan = preview(
            "sha",
            "tree",
            "a\n",
            &["b".into()],
            None,
            &json!({"profile": "contest"}),
        )?;
        let budget = synthetic_budget();
        let mut calls = Vec::new();
        let report =
            run_comparison_with(&plan, &plan.id, Some(&budget), &output, |spec, stage| {
                assert_eq!(spec.profile.as_deref(), Some("contest"));
                assert!(spec.timing_exclusive);
                calls.push((spec.invocations[0].arch.clone(), spec.patches.clone()));
                if calls.len() == 1 {
                    synthetic_run(stage, "first", "tree-baseline-rv")?;
                    Ok(0)
                } else {
                    anyhow::bail!("stop after first")
                }
            })?;
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0, "rv");
        assert!(calls[0].1.is_empty());
        assert_eq!(calls[1].0, "rv");
        assert_eq!(calls[1].1.len(), 1);
        assert!(calls[1].1[0].ends_with("manifest.patch"));
        assert!(
            report["execution_errors"][0]
                .as_str()
                .unwrap()
                .contains("stop after first")
        );
        assert_eq!(report["verified"], false);
        assert!(
            report["blockers"]
                .as_array()
                .unwrap()
                .contains(&json!("execution_failed"))
        );
        assert!(output.join("contest-report.json").is_file());
        Ok(())
    }

    #[test]
    fn report_recheck_detects_tampering_missing_budget_and_check_failures() -> Result<()> {
        let root = tempfile::tempdir()?;
        let plan = preview(
            "sha",
            "tree",
            "a\n",
            &["b".into()],
            None,
            &json!({"profile": "contest"}),
        )?;
        let budget = synthetic_budget();
        let plan_id = plan.id.clone();
        let report = passing_report(root.path(), &plan_id, &plan, &budget)?;
        assert!(report_blockers(&report, &plan, &plan_id, Some(&budget)).is_empty());

        let mut wrong_plan = report.clone();
        wrong_plan["plan_id"] = json!("other");
        assert!(
            report_blockers(&wrong_plan, &plan, &plan_id, Some(&budget))
                .contains(&"serial_report_plan_mismatch".into())
        );

        let mut wrong_budget = report.clone();
        wrong_budget["budget"]["sha256"] = json!("b".repeat(64));
        assert!(
            report_blockers(&wrong_budget, &plan, &plan_id, Some(&budget))
                .contains(&"serial_report_budget_mismatch".into())
        );

        let mut failed_check = report.clone();
        failed_check["checks"]["cleanup"]["passed"] = json!(false);
        let blockers = report_blockers(&failed_check, &plan, &plan_id, Some(&budget));
        assert!(blockers.contains(&"serial_verification_failed".into()));
        assert!(blockers.contains(&"serial_check_failed_cleanup".into()));

        let mut tampered = report.clone();
        let directory = Path::new(tampered["runs"][0]["directory"].as_str().unwrap());
        let log = directory.join("rv.log");
        fs::write(&log, b"changed")?;
        assert!(
            report_blockers(&tampered, &plan, &plan_id, Some(&budget))
                .contains(&"serial_evidence_conflict".into())
        );

        tampered["runs"][0]["directory"] = json!(root.path().join("missing").display().to_string());
        assert!(
            report_blockers(&tampered, &plan, &plan_id, Some(&budget))
                .contains(&"serial_evidence_missing".into())
        );
        Ok(())
    }

    #[test]
    fn atomic_manifest_write_is_exact_and_rejects_changed_baseline_or_symlink() -> Result<()> {
        let root = tempfile::tempdir()?;
        let runner = root.path().join("runner");
        fs::create_dir(&runner)?;
        let path = runner.join("contest.txt");
        fs::write(&path, b"a\n")?;
        atomic_replace_manifest(root.path(), b"a\n", b"a\nb\n")?;
        assert_eq!(fs::read(&path)?, b"a\nb\n");
        assert_eq!(fs::read_dir(&runner)?.count(), 1);
        let error = atomic_replace_manifest(root.path(), b"a\n", b"a\nc\n").unwrap_err();
        assert!(error.to_string().contains("changed before write"));
        assert_eq!(fs::read(&path)?, b"a\nb\n");

        fs::remove_file(&path)?;
        let target = root.path().join("target.txt");
        fs::write(&target, b"a\n")?;
        std::os::unix::fs::symlink(&target, &path)?;
        assert!(atomic_replace_manifest(root.path(), b"a\n", b"a\nb\n").is_err());
        assert_eq!(fs::read(&target)?, b"a\n");
        Ok(())
    }

    #[test]
    fn preview_execute_rejects_forged_plan_and_unconfirmed_budget() -> Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread().build()?;
        let dir = tempfile::tempdir()?;
        let mut db = runtime.block_on(Store::open(&dir.path().join("index")))?;
        let mut preview_action = |action| runtime.block_on(execute(action, &mut db));
        let plan = preview_action(Action::Plan {
            rev: "HEAD".into(),
            cases: vec!["xtest_preview01".into()],
            budget: None,
            confirm_budget: None,
        })?;
        let id = plan["plan_id"].as_str().unwrap();
        let forged = id.replace("xtest_preview01", "xtest_preview02");
        assert!(
            preview_action(Action::Apply {
                plan_id: forged,
                budget: None,
                confirm_budget: None,
                serial_report: None,
                write: false,
            })
            .is_err()
        );
        let verify = preview_action(Action::Verify {
            plan_id: id.into(),
            budget: Some("Cargo.toml".into()),
            confirm_budget: None,
            serial_report: None,
        })?;
        assert_eq!(verify["budget_input"]["trusted"], false);
        assert_eq!(verify["gate_failed"], true);
        assert_eq!(verify["verified"], false);
        assert_eq!(verify["plan"]["confirmed_budget"], Value::Null);
        for write in [false, true] {
            let apply = preview_action(Action::Apply {
                plan_id: id.into(),
                budget: None,
                confirm_budget: None,
                serial_report: None,
                write,
            })?;
            assert_eq!(apply["diff"], plan["diff"]);
            assert_eq!(apply["gate_failed"], write);
            assert_eq!(apply["verified"], false);
            assert_eq!(apply["written"], false);
        }
        Ok(())
    }
}
