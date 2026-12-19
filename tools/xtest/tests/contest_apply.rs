use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output},
};

use anyhow::{Context, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::tempdir;

fn git(root: &Path, args: &[&str]) -> Result<()> {
    let status = Command::new("git").current_dir(root).args(args).status()?;
    anyhow::ensure!(status.success(), "git {args:?} failed");
    Ok(())
}

fn run(repo: &Path, db: &Path, args: &[&str]) -> Result<Output> {
    run_env(repo, db, args, &[])
}

fn run_env(repo: &Path, db: &Path, args: &[&str], envs: &[(&str, String)]) -> Result<Output> {
    let resources = repo.parent().unwrap_or(repo).join("xtest-test-resources");
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtest"));
    command
        .current_dir(repo)
        .env("XTEST_RESOURCE_DIR", resources)
        .arg("--db")
        .arg(db)
        .arg("--json")
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    Ok(command.output()?)
}

fn data_value(output: &Output) -> Result<Value> {
    let value: Value = serde_json::from_slice(&output.stdout).with_context(|| {
        format!(
            "invalid stdout {:?} stderr {:?}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })?;
    Ok(value["data"].clone())
}

fn data(output: &Output) -> Result<Value> {
    anyhow::ensure!(
        output.status.success(),
        "command failed: stderr={} stdout={}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    data_value(output)
}

fn synthetic_run(root: &Path, id: &str, arch: &str, tree: &str) -> Result<Value> {
    let dir = root.join(id);
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec(&json!({
            "run_id": id,
            "arch": arch,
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
    fs::write(dir.join(format!("{arch}.log")), b"")?;
    let run = xtest::import::load(&dir)?;
    Ok(json!({
        "run_id": run.id,
        "directory": run.directory,
        "fingerprint": run.fingerprint,
        "source_tree": run.tree,
        "revision": run.revision,
    }))
}

#[test]
fn empty_serial_logs_cannot_verify_or_write_manifest() -> Result<()> {
    let temp = tempdir()?;
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join("runner"))?;
    fs::create_dir_all(repo.join("scripts"))?;
    fs::create_dir_all(repo.join("testdata"))?;
    fs::write(repo.join("runner/contest.txt"), "a\nc\n")?;
    fs::write(repo.join("testdata/sdcard-rv.img"), b"rv")?;
    fs::write(repo.join("testdata/sdcard-la.img"), b"la")?;
    fs::write(repo.join(".gitignore"), "testdata/*.img\ntarget/\n")?;
    fs::write(
        repo.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"test\"\n",
    )?;
    let container = repo.join("scripts/container.sh");
    fs::write(
        &container,
        "#!/usr/bin/env bash\nif [[ ${1:-} == --print-image ]]; then echo starryos-dev:20260510; \
         exit 0; fi\nexit 2\n",
    )?;
    fs::set_permissions(&container, fs::Permissions::from_mode(0o755))?;
    git(&repo, &["init", "-q"])?;
    git(&repo, &["config", "user.email", "xtest@example.invalid"])?;
    git(&repo, &["config", "user.name", "xtest"])?;
    git(&repo, &["add", "."])?;
    git(&repo, &["commit", "-q", "-m", "fixture"])?;

    let policy = json!({
        "version": 1, "profile": "contest",
        "total_time_limit_s": 3600, "ltp_time_limit_s": 1800,
        "safety_margin_s": 60, "approved_by": "reviewer",
    });
    let budget_bytes = serde_json::to_vec(&policy)?;
    let budget = temp.path().join("budget.json");
    fs::write(&budget, &budget_bytes)?;
    let budget_sha = format!("{:x}", Sha256::digest(&budget_bytes));
    let db = temp.path().join("index.sqlite3");
    let budget_arg = budget.to_string_lossy().into_owned();
    let plan = data(&run(
        &repo,
        &db,
        &[
            "contest",
            "plan",
            "--rev",
            "HEAD",
            "--case",
            "b",
            "--budget",
            &budget_arg,
            "--confirm-budget",
            &budget_sha,
        ],
    )?)?;
    let plan_id = plan["plan_id"].as_str().unwrap().to_owned();
    anyhow::ensure!(plan["verified"] == false);

    let serial = temp.path().join("serial");
    fs::create_dir(&serial)?;
    let mut runs = Vec::new();
    for (variant, arch) in [
        ("baseline", "rv"),
        ("target", "rv"),
        ("baseline", "la"),
        ("target", "la"),
    ] {
        let mut entry = synthetic_run(
            &serial,
            &format!("{variant}-{arch}"),
            arch,
            &format!("tree-{variant}-{arch}"),
        )?;
        entry["variant"] = json!(variant);
        entry["arch"] = json!(arch);
        runs.push(entry);
    }
    let checks = [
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
    ]
    .into_iter()
    .map(|name| (name.to_owned(), json!({"passed": true, "details": []})))
    .collect::<serde_json::Map<_, _>>();
    let report = json!({
        "schema_version": 1,
        "plan_id": plan_id,
        "plan": plan["plan"],
        "budget": {"sha256": budget_sha, "policy": policy},
        "runs": runs,
        "checks": checks,
        "blockers": [],
        "verified": true,
    });
    let report_path = temp.path().join("report.json");
    fs::write(&report_path, serde_json::to_vec_pretty(&report)?)?;
    let report_arg = report_path.to_string_lossy().into_owned();
    let common = [
        "--budget",
        &budget_arg,
        "--confirm-budget",
        &budget_sha,
        "--serial-report",
        &report_arg,
    ];

    // A self-declared passing report over empty guest logs must not admit or write.
    let mut args = vec!["contest", "verify", &plan_id];
    args.extend(common);
    let verify = run(&repo, &db, &args)?;
    anyhow::ensure!(!verify.status.success(), "verify unexpectedly succeeded");
    let verify = data_value(&verify)?;
    anyhow::ensure!(verify["verified"] == false, "{verify}");
    anyhow::ensure!(verify["gate_failed"] == true, "{verify}");
    anyhow::ensure!(!verify["blockers"].as_array().is_some_and(Vec::is_empty));

    let mut args = vec!["contest", "apply", &plan_id, "--write"];
    args.extend(common);
    let applied = run(&repo, &db, &args)?;
    anyhow::ensure!(!applied.status.success(), "apply unexpectedly succeeded");
    let applied = data_value(&applied)?;
    anyhow::ensure!(
        applied["verified"] == false
            && applied["written"] == false
            && applied["gate_failed"] == true,
        "{applied}"
    );
    anyhow::ensure!(fs::read_to_string(repo.join("runner/contest.txt"))? == "a\nc\n");
    let names = fs::read_dir(repo.join("runner"))?
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    anyhow::ensure!(
        names == [std::ffi::OsString::from("contest.txt")],
        "{names:?}"
    );
    Ok(())
}

#[test]
fn plan_binds_both_arch_disks_and_replacement_changes_plan_id() -> Result<()> {
    let temp = tempdir()?;
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join("runner"))?;
    fs::create_dir_all(repo.join("scripts"))?;
    fs::create_dir_all(repo.join("testdata"))?;
    fs::write(repo.join("runner/contest.txt"), "a\nc\n")?;
    fs::write(repo.join("testdata/sdcard-rv.img"), b"rv-original")?;
    fs::write(repo.join("testdata/sdcard-la.img"), b"la-original")?;
    fs::write(repo.join(".gitignore"), "testdata/*.img\ntarget/\n")?;
    fs::write(
        repo.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"test\"\n",
    )?;
    let container = repo.join("scripts/container.sh");
    fs::write(
        &container,
        "#!/usr/bin/env bash\nif [[ ${1:-} == --print-image ]]; then echo starryos-dev:20260510; \
         exit 0; fi\nexit 2\n",
    )?;
    fs::set_permissions(&container, fs::Permissions::from_mode(0o755))?;
    git(&repo, &["init", "-q"])?;
    git(&repo, &["config", "user.email", "xtest@example.invalid"])?;
    git(&repo, &["config", "user.name", "xtest"])?;
    git(&repo, &["add", "."])?;
    git(&repo, &["commit", "-q", "-m", "fixture"])?;

    let budget = temp.path().join("budget.json");
    let budget_bytes = serde_json::to_vec(&json!({
        "version": 1, "profile": "contest",
        "total_time_limit_s": 3600, "ltp_time_limit_s": 1800,
        "safety_margin_s": 60, "approved_by": "reviewer",
    }))?;
    fs::write(&budget, &budget_bytes)?;
    let budget_sha = format!("{:x}", Sha256::digest(&budget_bytes));
    let budget_arg = budget.to_string_lossy().into_owned();
    let db = temp.path().join("index.sqlite3");
    let plan_args = [
        "contest",
        "plan",
        "--rev",
        "HEAD",
        "--case",
        "b",
        "--budget",
        &budget_arg,
        "--confirm-budget",
        &budget_sha,
    ];
    let plan = data(&run(&repo, &db, &plan_args)?)?;
    let original_id = plan["plan_id"].as_str().unwrap().to_owned();
    let environment = &plan["plan"]["environment"];
    anyhow::ensure!(
        environment["test_disks"]["rv"] == json!(format!("{:x}", Sha256::digest(b"rv-original"))),
        "{environment}"
    );
    anyhow::ensure!(
        environment["test_disks"]["la"] == json!(format!("{:x}", Sha256::digest(b"la-original"))),
        "{environment}"
    );

    fs::write(repo.join("testdata/sdcard-la.img"), b"la-replaced")?;
    let replaced = data(&run(&repo, &db, &plan_args)?)?;
    anyhow::ensure!(
        original_id == plan["plan_id"].as_str().unwrap() && replaced["plan_id"] != plan["plan_id"],
        "{replaced:#}"
    );
    anyhow::ensure!(
        replaced["plan"]["environment"]["test_disks"]["rv"]
            == json!(format!("{:x}", Sha256::digest(b"rv-original")))
            && replaced["plan"]["environment"]["test_disks"]["la"]
                == json!(format!("{:x}", Sha256::digest(b"la-replaced"))),
        "{replaced:#}"
    );
    Ok(())
}

const RUNNER_SOURCE_SHA256: &str =
    "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3";

// Serial comparisons hold the cross-tree exclusive timing lease; keep parallel
// test cases in this binary from colliding on the shared host resource pool.
static COMPARE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn failed_data(output: &Output) -> Result<Value> {
    anyhow::ensure!(!output.status.success(), "command unexpectedly succeeded");
    data_value(output)
}

struct LegalFixture {
    repo: std::path::PathBuf,
    db: std::path::PathBuf,
    budget: std::path::PathBuf,
    budget_arg: String,
    budget_sha: String,
    policy: Value,
    envs: Vec<(&'static str, String)>,
    plan_id: String,
    report_path: std::path::PathBuf,
    report: Value,
}

impl LegalFixture {
    fn new(temp: &Path) -> Result<Self> {
        let repo = temp.join("repo");
        fs::create_dir_all(repo.join("runner"))?;
        fs::create_dir_all(repo.join("scripts"))?;
        fs::create_dir_all(repo.join("testdata"))?;
        fs::write(repo.join("runner/contest.txt"), "a\nc\n")?;
        fs::write(repo.join("testdata/sdcard-rv.img"), b"rv")?;
        fs::write(repo.join("testdata/sdcard-la.img"), b"la")?;
        fs::write(repo.join(".gitignore"), "testdata/*.img\ntarget/\n")?;
        fs::write(
            repo.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"test\"\n",
        )?;
        let container = repo.join("scripts/container.sh");
        fs::write(
            &container,
            "#!/usr/bin/env bash\nif [[ ${1:-} == --print-image ]]; then echo \
             starryos-dev:20260510; exit 0; fi\nexec \"$@\"\n",
        )?;
        fs::set_permissions(&container, fs::Permissions::from_mode(0o755))?;
        let full_run = repo.join("scripts/full_run.py");
        fs::write(
            &full_run,
            format!(
                r#####"import hashlib, json, os, sys
from pathlib import Path
if len(sys.argv) == 3 and sys.argv[1] == "--plan":
    names = Path("runner/contest.txt").read_text().splitlines()
    print(json.dumps({{"musl": names, "glibc": names}}))
    raise SystemExit(0)
if len(sys.argv) == 5 and sys.argv[1] == "--run":
    arch, container = sys.argv[2], sys.argv[4]
    out = Path(os.environ["CONTAINER_TEST_RESULTS_DIR"])
    inputs = json.loads((out / "inputs.json").read_text())
    names = Path("runner/contest.txt").read_text().splitlines()
    manifest_bytes = Path("runner/contest.txt").read_bytes()
    manifest = hashlib.sha256(manifest_bytes).hexdigest()
    lines = [f"LTP profile: contest ({{len(names)}} requested)"]
    for libc in ("musl", "glibc"):
        lines.append(f"#### OS COMP TEST GROUP START ltp-{{libc}} ####")
        for name in names:
            lines.append(f"RUN LTP CASE {{name}}")
            lines.append("x.c:1: TPASS: ok")
            lines.append(f"FAIL LTP CASE {{name}} : 0")
        lines.append(f"#### OS COMP TEST GROUP END ltp-{{libc}} ####")
    lines.append(f"LTP profile: contest ({{len(names)}} executed, {{len(names)}} requested)")
    for group in ("lmbench", "unixbench"):
        for libc in ("musl", "glibc"):
            lines.append(f"#### OS COMP TEST GROUP START {{group}}-{{libc}} ####")
            if group == "unixbench":
                lines.append(f"Unixbench PIPE test({{libc}}): 1.0")
            lines.append(f"#### OS COMP TEST GROUP END {{group}}-{{libc}} ####")
    (out / f"{{arch}}.log").write_text("\n".join(lines) + "\n")
    timeline = [
        "0.100 Launching: qemu-system",
        "0.200 #### OS COMP TEST GROUP START ltp-musl ####",
        "1.000 #### OS COMP TEST GROUP END ltp-musl ####",
        "1.100 #### OS COMP TEST GROUP START ltp-glibc ####",
        "2.000 #### OS COMP TEST GROUP END ltp-glibc ####",
        "2.100 #### OS COMP TEST GROUP START lmbench-musl ####",
        "2.200 #### OS COMP TEST GROUP END lmbench-musl ####",
        "2.300 #### OS COMP TEST GROUP START lmbench-glibc ####",
        "2.400 #### OS COMP TEST GROUP END lmbench-glibc ####",
        "2.500 #### OS COMP TEST GROUP START unixbench-musl ####",
        "2.600 #### OS COMP TEST GROUP END unixbench-musl ####",
        "2.700 #### OS COMP TEST GROUP START unixbench-glibc ####",
        "3.000 #### OS COMP TEST GROUP END unixbench-glibc ####",
    ]
    (out / f"{{arch}}-timeline.log").write_text("\n".join(timeline) + "\n")
    ltp = {{libc: {{"expected": len(names), "started": len(names), "statuses": len(names),
                  "nonzero": 0, "timeouts": 0}} for libc in ("musl", "glibc")}}
    summary = {{"mode": "full", "complete": True, "errors": [], "ltp": ltp,
               "unixbench": {{"musl": ["PIPE"], "glibc": ["PIPE"]}},
               "assertions": "not evaluated"}}
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    payload = {{
        "run_id": inputs["run_id"], "arch": arch, "mode": "full", "revision": sys.argv[3],
        "source_tree": inputs["source_tree"], "source_verified": True, "source_conflict": False,
        "artifact_conflicts": [], "expected": {{"musl": names, "glibc": names}},
        "profile": "contest", "contest_manifest_sha256": manifest,
        "timing_exclusive": bool(inputs.get("timing_exclusive")),
        "container": container, "container_id": inputs["container_id"],
        "image_sha256": inputs["image_sha256"],
        "environment": {{"MEM": os.environ.get("MEM"), "SMP": os.environ.get("SMP"),
                        "SNAPSHOT": os.environ.get("SNAPSHOT"),
                        "RUSTUP_TOOLCHAIN": os.environ.get("RUSTUP_TOOLCHAIN"),
                        "LTP_PROFILE": os.environ.get("LTP_PROFILE")}},
        "build_environment": {{"LTP_PROFILE": os.environ.get("LTP_PROFILE"),
                              "RUSTUP_TOOLCHAIN": os.environ.get("RUSTUP_TOOLCHAIN")}},
        "elf_sha256": "e" * 64, "runner_sha256": manifest,
        "runner_source_sha256": "{runner_source}",
        "qemu_command": ["qemu-system-riscv64", "-kernel", "x.elf", "-snapshot"],
        "launch_check": "passed",
    }}
    (out / "manifest.json").write_text(json.dumps(payload, indent=2) + "\n")
    raise SystemExit(0)
raise SystemExit(2)
"#####,
                runner_source = RUNNER_SOURCE_SHA256
            ),
        )?;
        git(&repo, &["init", "-q"])?;
        git(&repo, &["config", "user.email", "xtest@example.invalid"])?;
        git(&repo, &["config", "user.name", "xtest"])?;
        git(&repo, &["add", "."])?;
        git(&repo, &["commit", "-q", "-m", "fixture"])?;

        let bin = temp.join("bin");
        fs::create_dir(&bin)?;
        let docker = bin.join("docker");
        fs::write(
            &docker,
            "#!/usr/bin/env bash\nif [[ ${1:-} == image && ${2:-} == inspect ]]; then echo \
             \"sha256:$(printf 'a%.0s' {1..64})\"; exit 0; fi\nexit 2\n",
        )?;
        fs::set_permissions(&docker, fs::Permissions::from_mode(0o755))?;
        let path_env = format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let envs = vec![("PATH", path_env)];

        let policy = json!({
            "version": 1, "profile": "contest",
            "total_time_limit_s": 3600, "ltp_time_limit_s": 1800,
            "safety_margin_s": 60, "approved_by": "reviewer",
        });
        let budget_bytes = serde_json::to_vec(&policy)?;
        let budget = temp.join("budget.json");
        fs::write(&budget, &budget_bytes)?;
        let budget_sha = format!("{:x}", Sha256::digest(&budget_bytes));
        let budget_arg = budget.to_string_lossy().into_owned();
        let db = temp.join("index.sqlite3");
        let mut fixture = Self {
            repo,
            db,
            budget,
            budget_arg,
            budget_sha,
            policy,
            envs,
            plan_id: String::new(),
            report_path: temp.join("serial/contest-report.json"),
            report: Value::Null,
        };
        let plan = data(&fixture.run_owned(&fixture.plan_args())?)?;
        anyhow::ensure!(plan["verified"] == false, "{plan:#}");
        let environment = &plan["plan"]["environment"];
        anyhow::ensure!(
            environment["test_disks"]["rv"] == json!(format!("{:x}", Sha256::digest(b"rv")))
                && environment["test_disks"]["la"] == json!(format!("{:x}", Sha256::digest(b"la"))),
            "{environment}"
        );
        fixture.plan_id = plan["plan_id"].as_str().unwrap().to_owned();
        let output = temp.join("serial");
        let output_arg = output.to_string_lossy().into_owned();
        let compared = {
            let _guard = COMPARE_LOCK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            data(&fixture.run_owned(&[
                "contest".into(),
                "compare".into(),
                fixture.plan_id.clone(),
                "--budget".into(),
                fixture.budget_arg.clone(),
                "--confirm-budget".into(),
                fixture.budget_sha.clone(),
                "--output".into(),
                output_arg,
            ])?)?
        };
        anyhow::ensure!(compared["verified"] == true, "{compared}");
        anyhow::ensure!(compared["blockers"] == json!([]));
        fixture.report = serde_json::from_slice(&fs::read(&fixture.report_path)?)?;
        Ok(fixture)
    }

    fn run_owned(&self, args: &[String]) -> Result<Output> {
        let args = args.iter().map(String::as_str).collect::<Vec<_>>();
        run_env(&self.repo, &self.db, &args, &self.envs)
    }

    fn plan_args(&self) -> Vec<String> {
        vec![
            "contest".into(),
            "plan".into(),
            "--rev".into(),
            "HEAD".into(),
            "--case".into(),
            "b".into(),
            "--budget".into(),
            self.budget_arg.clone(),
            "--confirm-budget".into(),
            self.budget_sha.clone(),
        ]
    }

    fn verify_args(&self, report: &Path) -> Vec<String> {
        vec![
            "contest".into(),
            "verify".into(),
            self.plan_id.clone(),
            "--budget".into(),
            self.budget_arg.clone(),
            "--confirm-budget".into(),
            self.budget_sha.clone(),
            "--serial-report".into(),
            report.to_string_lossy().into_owned(),
        ]
    }

    fn apply_args(&self, report: &Path, write: bool) -> Vec<String> {
        let mut args = vec![
            "contest".into(),
            "apply".into(),
            self.plan_id.clone(),
            "--budget".into(),
            self.budget_arg.clone(),
            "--confirm-budget".into(),
            self.budget_sha.clone(),
            "--serial-report".into(),
            report.to_string_lossy().into_owned(),
        ];
        if write {
            args.push("--write".into());
        }
        args
    }

    fn write_report(&self, name: &str, report: &Value) -> Result<std::path::PathBuf> {
        let path = self
            .repo
            .parent()
            .unwrap()
            .join("fixture-reports")
            .join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, serde_json::to_vec_pretty(report)?)?;
        Ok(path)
    }
}

#[test]
fn selected_flaky_candidate_blocks_even_a_valid_serial_report() -> Result<()> {
    let temp = tempdir()?;
    let fixture = LegalFixture::new(temp.path())?;
    let tree = fixture.report["plan"]["tree"].as_str().unwrap();
    let hash = "a".repeat(64);
    let mut sample = xtest::model::Run {
        mode: "runner".into(),
        tree: Some(tree.into()),
        source_verified: true,
        complete: Some(true),
        manifest: json!({
            "arch":"rv","expected":{"musl":["b"]},"replay":{"libc":"musl"},
            "launch_check":"passed","build_environment":{"TEST_ONLY":"replay:musl"},
            "image_sha256":hash,"elf_sha256":hash,"runner_sha256":hash,
            "container_id":hash,"qemu_version":"9",
            "environment":{"MEM":"1G","SMP":"2","SNAPSHOT":"y",
                           "RUSTUP_TOOLCHAIN":"stable","FULL_TIMEOUT":"86400"}
        }),
        attempts: vec![xtest::model::Attempt {
            arch: "rv".into(),
            libc: "musl".into(),
            name: "b".into(),
            ordinal: 1,
            log: "rv.log".into(),
            start: Some(1),
            end: Some(3),
            cleaned: Some(true),
            assertions: [("TPASS".into(), vec![2])].into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    tokio::runtime::Builder::new_current_thread()
        .build()?
        .block_on(async {
            let mut db = xtest::store::Store::open(&fixture.db).await?;
            for code in [0, 1] {
                sample.id = format!("retry-{code}");
                sample.fingerprint = sample.id.clone();
                sample.attempts[0].exit = Some(code);
                db.put(&sample).await?;
            }
            Ok::<_, anyhow::Error>(())
        })?;
    for args in [
        fixture.verify_args(&fixture.report_path),
        fixture.apply_args(&fixture.report_path, true),
    ] {
        let result = failed_data(&fixture.run_owned(&args)?)?;
        assert_eq!(result["blockers"], json!(["candidate:b:flaky"]));
        assert_eq!(result["written"], false);
        assert_eq!(
            fs::read(fixture.repo.join("runner/contest.txt"))?,
            b"a\nc\n"
        );
    }
    Ok(())
}

#[test]
fn compare_lifecycle_profile_feedback_verifies_and_writes_manifest() -> Result<()> {
    let temp = tempdir()?;
    let fixture = LegalFixture::new(temp.path())?;
    let manifest = fixture.repo.join("runner/contest.txt");
    let verify = data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(verify["verified"] == true, "{verify}");
    anyhow::ensure!(verify["blockers"] == json!([]));
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nc\n");

    let preview = data(&fixture.run_owned(&fixture.apply_args(&fixture.report_path, false))?)?;
    anyhow::ensure!(preview["verified"] == true && preview["written"] == false);
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nc\n");

    // Conflicting confirmation changes the plan binding and is rejected.
    let wrong = "0".repeat(64);
    let rejected = fixture.run_owned(&[
        "contest".into(),
        "apply".into(),
        fixture.plan_id.clone(),
        "--budget".into(),
        fixture.budget_arg.clone(),
        "--confirm-budget".into(),
        wrong,
        "--serial-report".into(),
        fixture.report_path.to_string_lossy().into_owned(),
        "--write".into(),
    ])?;
    anyhow::ensure!(!rejected.status.success());
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nc\n");

    // A changed target manifest invalidates the plan before writing.
    fs::write(&manifest, "x\n")?;
    let invalid = fixture.run_owned(&fixture.apply_args(&fixture.report_path, true))?;
    anyhow::ensure!(!invalid.status.success());
    anyhow::ensure!(fs::read_to_string(&manifest)? == "x\n");
    fs::write(&manifest, "a\nc\n")?;

    let applied = data(&fixture.run_owned(&fixture.apply_args(&fixture.report_path, true))?)?;
    anyhow::ensure!(
        applied["verified"] == true && applied["written"] == true,
        "{applied}"
    );
    anyhow::ensure!(applied["gate_failed"] == false);
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nb\nc\n");
    let names = fs::read_dir(fixture.repo.join("runner"))?
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    anyhow::ensure!(
        names == [std::ffi::OsString::from("contest.txt")],
        "{names:?}"
    );
    Ok(())
}

#[test]
fn tampered_report_slots_originals_budget_and_baseline_are_rejected() -> Result<()> {
    let temp = tempdir()?;
    let fixture = LegalFixture::new(temp.path())?;
    let manifest = fixture.repo.join("runner/contest.txt");
    let baseline = "a\nc\n";
    let verify = data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(verify["verified"] == true, "{verify}");

    let mut reordered = fixture.report.clone();
    reordered["runs"].as_array_mut().unwrap().swap(1, 2);
    let reordered = fixture.write_report("reordered.json", &reordered)?;
    let result = failed_data(&fixture.run_owned(&fixture.verify_args(&reordered))?)?;
    assert!(
        result["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("serial_check_failed_isolated_timing"))
    );

    // Even a report updated to match the modified original must prove the planned tree.
    let mut forged = fixture.report.clone();
    let mut originals = Vec::new();
    for slot in [1, 3] {
        let entry = &mut forged["runs"][slot];
        let dir = Path::new(entry["directory"].as_str().unwrap()).to_owned();
        let path = dir.join("manifest.json");
        let bytes = fs::read(&path)?;
        let mut value: Value = serde_json::from_slice(&bytes)?;
        value["source_tree"] = fixture.report["plan"]["tree"].clone();
        fs::write(&path, serde_json::to_vec(&value)?)?;
        originals.push((path, bytes));
        entry["source_tree"] = value["source_tree"].clone();
        entry["fingerprint"] = json!(xtest::import::load(&dir)?.fingerprint);
    }
    let path = fixture.write_report("wrong-tree.json", &forged)?;
    let rejected = fixture.run_owned(&fixture.apply_args(&path, true))?;
    assert!(!rejected.status.success());
    assert_eq!(fs::read_to_string(&manifest)?, baseline);
    for (path, bytes) in originals {
        fs::write(path, bytes)?;
    }

    // A report entry claiming another architecture must not pass as that slot.
    let mut swapped = fixture.report.clone();
    let rv = swapped["runs"][0]["arch"].clone();
    swapped["runs"][0]["arch"] = swapped["runs"][2]["arch"].clone();
    swapped["runs"][2]["arch"] = rv;
    let swapped_path = fixture.write_report("swapped-arch.json", &swapped)?;
    let rejected = failed_data(&fixture.run_owned(&fixture.verify_args(&swapped_path))?)?;
    anyhow::ensure!(
        rejected["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("serial_evidence_conflict")),
        "{rejected}"
    );

    let mut wrong_arch = fixture.report.clone();
    wrong_arch["runs"][0]["arch"] = json!("arm");
    let wrong_arch_path = fixture.write_report("wrong-arch.json", &wrong_arch)?;
    let rejected = failed_data(&fixture.run_owned(&fixture.verify_args(&wrong_arch_path))?)?;
    anyhow::ensure!(
        rejected["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("serial_evidence_malformed")),
        "{rejected}"
    );

    let mut duplicate = fixture.report.clone();
    duplicate["runs"][3] = duplicate["runs"][0].clone();
    let duplicate_path = fixture.write_report("duplicate-slot.json", &duplicate)?;
    let rejected = failed_data(&fixture.run_owned(&fixture.verify_args(&duplicate_path))?)?;
    let blockers = rejected["blockers"].as_array().unwrap();
    anyhow::ensure!(
        blockers.contains(&json!("serial_evidence_duplicate"))
            && blockers.contains(&json!("serial_evidence_incomplete")),
        "{rejected}"
    );

    // Replacing a loaded original must invalidate its matching evidence.
    let directory = fixture.report["runs"][0]["directory"].as_str().unwrap();
    let log = Path::new(directory).join("rv.log");
    let original_log = fs::read(&log)?;
    fs::write(&log, b"replaced log\n")?;
    let rejected = failed_data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(
        rejected["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("serial_evidence_conflict")),
        "{rejected}"
    );
    fs::write(&log, &original_log)?;
    let restored = data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(restored["verified"] == true, "{restored}");

    // Changing the budget bytes changes the plan binding and invalidates the old plan.
    let original_budget = fs::read(&fixture.budget)?;
    let mut changed_policy = fixture.policy.clone();
    changed_policy["total_time_limit_s"] = json!(7200);
    let changed_budget = serde_json::to_vec(&changed_policy)?;
    fs::write(&fixture.budget, &changed_budget)?;
    let changed_sha = format!("{:x}", Sha256::digest(&changed_budget));
    let rejected = fixture.run_owned(&[
        "contest".into(),
        "verify".into(),
        fixture.plan_id.clone(),
        "--budget".into(),
        fixture.budget_arg.clone(),
        "--confirm-budget".into(),
        changed_sha.clone(),
        "--serial-report".into(),
        fixture.report_path.to_string_lossy().into_owned(),
    ])?;
    anyhow::ensure!(!rejected.status.success());
    let recreated = data(&fixture.run_owned(&[
        "contest".into(),
        "plan".into(),
        "--rev".into(),
        "HEAD".into(),
        "--case".into(),
        "b".into(),
        "--budget".into(),
        fixture.budget_arg.clone(),
        "--confirm-budget".into(),
        changed_sha,
    ])?)?;
    anyhow::ensure!(recreated["plan_id"] != fixture.plan_id, "{recreated:#}");
    fs::write(&fixture.budget, &original_budget)?;

    // Changing the baseline manifest blocks verify and leaves the file untouched.
    fs::write(&manifest, "a\nd\n")?;
    let rejected = failed_data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(
        rejected["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("worktree_manifest_mismatch")),
        "{rejected}"
    );
    let rejected_write =
        failed_data(&fixture.run_owned(&fixture.apply_args(&fixture.report_path, true))?)?;
    anyhow::ensure!(rejected_write["written"] == false, "{rejected_write}");
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nd\n");
    fs::write(&manifest, baseline)?;
    let restored = data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(restored["verified"] == true, "{restored}");
    Ok(())
}

#[test]
fn replaced_test_disk_invalidates_verify_and_apply_then_changes_plan() -> Result<()> {
    let temp = tempdir()?;
    let fixture = LegalFixture::new(temp.path())?;
    let manifest = fixture.repo.join("runner/contest.txt");
    let verify = data(&fixture.run_owned(&fixture.verify_args(&fixture.report_path))?)?;
    anyhow::ensure!(verify["verified"] == true, "{verify}");

    fs::write(fixture.repo.join("testdata/sdcard-la.img"), b"la-replaced")?;
    let stale_verify = fixture.run_owned(&fixture.verify_args(&fixture.report_path))?;
    anyhow::ensure!(!stale_verify.status.success());
    let stale_apply = fixture.run_owned(&fixture.apply_args(&fixture.report_path, true))?;
    anyhow::ensure!(!stale_apply.status.success());
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nc\n");
    let names = fs::read_dir(fixture.repo.join("runner"))?
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    anyhow::ensure!(
        names == [std::ffi::OsString::from("contest.txt")],
        "{names:?}"
    );

    let la_plan = data(&fixture.run_owned(&fixture.plan_args())?)?;
    anyhow::ensure!(la_plan["plan_id"] != fixture.plan_id, "{la_plan:#}");
    anyhow::ensure!(
        la_plan["plan"]["environment"]["test_disks"]["rv"]
            == json!(format!("{:x}", Sha256::digest(b"rv")))
            && la_plan["plan"]["environment"]["test_disks"]["la"]
                == json!(format!("{:x}", Sha256::digest(b"la-replaced"))),
        "{la_plan:#}"
    );

    fs::write(fixture.repo.join("testdata/sdcard-rv.img"), b"rv-replaced")?;
    let rv_plan = data(&fixture.run_owned(&fixture.plan_args())?)?;
    anyhow::ensure!(rv_plan["plan_id"] != la_plan["plan_id"], "{rv_plan:#}");
    anyhow::ensure!(
        rv_plan["plan"]["environment"]["test_disks"]["rv"]
            == json!(format!("{:x}", Sha256::digest(b"rv-replaced")))
            && rv_plan["plan"]["environment"]["test_disks"]["la"]
                == json!(format!("{:x}", Sha256::digest(b"la-replaced"))),
        "{rv_plan:#}"
    );
    Ok(())
}

#[test]
fn forged_plan_and_unconfirmed_budget_are_rejected() -> Result<()> {
    let temp = tempdir()?;
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join("runner"))?;
    fs::create_dir_all(repo.join("scripts"))?;
    fs::create_dir_all(repo.join("testdata"))?;
    fs::write(repo.join("runner/contest.txt"), "a\nc\n")?;
    fs::write(repo.join("testdata/sdcard-rv.img"), b"rv")?;
    fs::write(repo.join("testdata/sdcard-la.img"), b"la")?;
    fs::write(repo.join(".gitignore"), "testdata/*.img\ntarget/\n")?;
    fs::write(
        repo.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"test\"\n",
    )?;
    let container = repo.join("scripts/container.sh");
    fs::write(
        &container,
        "#!/usr/bin/env bash\nif [[ ${1:-} == --print-image ]]; then echo starryos-dev:20260510; \
         exit 0; fi\nexit 2\n",
    )?;
    fs::set_permissions(&container, fs::Permissions::from_mode(0o755))?;
    git(&repo, &["init", "-q"])?;
    git(&repo, &["config", "user.email", "xtest@example.invalid"])?;
    git(&repo, &["config", "user.name", "xtest"])?;
    git(&repo, &["add", "."])?;
    git(&repo, &["commit", "-q", "-m", "fixture"])?;
    let bin = temp.path().join("bin");
    fs::create_dir(&bin)?;
    let docker = bin.join("docker");
    fs::write(
        &docker,
        "#!/usr/bin/env bash\nif [[ ${1:-} == image && ${2:-} == inspect ]]; then echo \
         \"sha256:$(printf 'a%.0s' {1..64})\"; exit 0; fi\nexit 2\n",
    )?;
    fs::set_permissions(&docker, fs::Permissions::from_mode(0o755))?;
    let path_env = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let envs = [("PATH", path_env)];
    let db = temp.path().join("index.sqlite3");
    let manifest = repo.join("runner/contest.txt");

    let plan = data(&run_env(
        &repo,
        &db,
        &["contest", "plan", "--rev", "HEAD", "--case", "b"],
        &envs,
    )?)?;
    let plan_id = plan["plan_id"].as_str().unwrap().to_owned();
    let forged = plan_id.replace(":b:", ":c:");
    anyhow::ensure!(forged != plan_id);
    let rejected = run_env(&repo, &db, &["contest", "apply", &forged, "--write"], &envs)?;
    anyhow::ensure!(!rejected.status.success());
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nc\n");

    let bad_budget = temp.path().join("bad-budget.json");
    fs::write(&bad_budget, b"{}")?;
    let bad_budget_arg = bad_budget.to_string_lossy().into_owned();
    let verify = failed_data(&run_env(
        &repo,
        &db,
        &["contest", "verify", &plan_id, "--budget", &bad_budget_arg],
        &envs,
    )?)?;
    anyhow::ensure!(verify["budget_input"]["trusted"] == false, "{verify}");
    anyhow::ensure!(verify["gate_failed"] == true);
    anyhow::ensure!(verify["verified"] == false);
    anyhow::ensure!(verify["plan"]["confirmed_budget"] == Value::Null);
    anyhow::ensure!(
        verify["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("untrusted_budget_input"))
    );

    let preview = data(&run_env(
        &repo,
        &db,
        &["contest", "apply", &plan_id, "--budget", &bad_budget_arg],
        &envs,
    )?)?;
    anyhow::ensure!(preview["diff"] == plan["diff"]);
    anyhow::ensure!(preview["gate_failed"] == false);
    anyhow::ensure!(preview["verified"] == false && preview["written"] == false);

    let rejected_write = failed_data(&run_env(
        &repo,
        &db,
        &[
            "contest",
            "apply",
            &plan_id,
            "--budget",
            &bad_budget_arg,
            "--write",
        ],
        &envs,
    )?)?;
    anyhow::ensure!(rejected_write["diff"] == plan["diff"]);
    anyhow::ensure!(rejected_write["gate_failed"] == true);
    anyhow::ensure!(rejected_write["verified"] == false);
    anyhow::ensure!(rejected_write["written"] == false);
    anyhow::ensure!(fs::read_to_string(&manifest)? == "a\nc\n");
    Ok(())
}
