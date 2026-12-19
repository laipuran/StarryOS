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
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtest"));
    command
        .current_dir(repo)
        .arg("--db")
        .arg(db)
        .arg("--json")
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    Ok(command.output()?)
}

fn data(output: &Output) -> Result<Value> {
    anyhow::ensure!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).with_context(|| {
        format!(
            "invalid stdout {:?} stderr {:?}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })?;
    Ok(value["data"].clone())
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
fn verified_plan_is_invalidated_by_changes_and_written_atomically() -> Result<()> {
    let temp = tempdir()?;
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join("runner"))?;
    fs::create_dir_all(repo.join("scripts"))?;
    fs::write(repo.join("runner/contest.txt"), "a\nc\n")?;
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

    let mut args = vec!["contest", "verify", &plan_id];
    args.extend(common);
    let verify = data(&run(&repo, &db, &args)?)?;
    anyhow::ensure!(verify["verified"] == true, "{verify}");
    anyhow::ensure!(verify["blockers"] == json!([]));

    let mut args = vec!["contest", "apply", &plan_id];
    args.extend(common);
    let preview = data(&run(&repo, &db, &args)?)?;
    anyhow::ensure!(preview["verified"] == true && preview["written"] == false);
    anyhow::ensure!(fs::read_to_string(repo.join("runner/contest.txt"))? == "a\nc\n");

    // Conflicting confirmation changes the plan binding and is rejected.
    let wrong = "0".repeat(64);
    let args = [
        "contest",
        "apply",
        &plan_id,
        "--budget",
        &budget_arg,
        "--confirm-budget",
        &wrong,
        "--serial-report",
        &report_arg,
        "--write",
    ];
    let rejected = run(&repo, &db, &args)?;
    anyhow::ensure!(!rejected.status.success());
    anyhow::ensure!(fs::read_to_string(repo.join("runner/contest.txt"))? == "a\nc\n");

    // A changed target manifest invalidates the plan before writing.
    fs::write(repo.join("runner/contest.txt"), "x\n")?;
    let mut args = vec!["contest", "apply", &plan_id, "--write"];
    args.extend(common);
    let invalid = run(&repo, &db, &args)?;
    anyhow::ensure!(!invalid.status.success());
    anyhow::ensure!(fs::read_to_string(repo.join("runner/contest.txt"))? == "x\n");
    fs::write(repo.join("runner/contest.txt"), "a\nc\n")?;

    let mut args = vec!["contest", "apply", &plan_id, "--write"];
    args.extend(common);
    let applied = data(&run(&repo, &db, &args)?)?;
    anyhow::ensure!(
        applied["verified"] == true && applied["written"] == true,
        "{applied}"
    );
    anyhow::ensure!(applied["gate_failed"] == false);
    anyhow::ensure!(fs::read_to_string(repo.join("runner/contest.txt"))? == "a\nb\nc\n");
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
fn compare_lifecycle_profile_feedback_verifies_and_writes_manifest() -> Result<()> {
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
         exit 0; fi\nexec \"$@\"\n",
    )?;
    fs::set_permissions(&container, fs::Permissions::from_mode(0o755))?;
    let full_run = repo.join("scripts/full_run.py");
    fs::write(
        &full_run,
        r#####"import hashlib, json, os, sys
from pathlib import Path
if len(sys.argv) == 3 and sys.argv[1] == "--plan":
    names = Path("runner/contest.txt").read_text().splitlines()
    print(json.dumps({"musl": names, "glibc": names}))
    raise SystemExit(0)
if len(sys.argv) == 5 and sys.argv[1] == "--run":
    arch = sys.argv[2]
    out = Path(os.environ["CONTAINER_TEST_RESULTS_DIR"])
    inputs = json.loads((out / "inputs.json").read_text())
    names = Path("runner/contest.txt").read_text().splitlines()
    manifest_bytes = Path("runner/contest.txt").read_bytes()
    manifest = hashlib.sha256(manifest_bytes).hexdigest()
    lines = [f"LTP profile: contest ({len(names)} requested)"]
    for libc in ("musl", "glibc"):
        lines.append(f"#### OS COMP TEST GROUP START ltp-{libc} ####")
        for name in names:
            lines.append(f"RUN LTP CASE {name}")
            lines.append("x.c:1: TPASS: ok")
            lines.append(f"FAIL LTP CASE {name} : 0")
        lines.append(f"#### OS COMP TEST GROUP END ltp-{libc} ####")
    lines.append(f"LTP profile: contest ({len(names)} executed, {len(names)} requested)")
    for group in ("lmbench", "unixbench"):
        for libc in ("musl", "glibc"):
            lines.append(f"#### OS COMP TEST GROUP START {group}-{libc} ####")
            if group == "unixbench":
                lines.append(f"Unixbench PIPE test({libc}): 1.0")
            lines.append(f"#### OS COMP TEST GROUP END {group}-{libc} ####")
    (out / f"{arch}.log").write_text("\n".join(lines) + "\n")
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
    (out / f"{arch}-timeline.log").write_text("\n".join(timeline) + "\n")
    ltp = {libc: {"expected": len(names), "started": len(names), "statuses": len(names),
                  "nonzero": 0, "timeouts": 0} for libc in ("musl", "glibc")}
    summary = {"mode": "full", "complete": True, "errors": [], "ltp": ltp,
               "unixbench": {"musl": ["PIPE"], "glibc": ["PIPE"]},
               "assertions": "not evaluated"}
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    payload = {
        "run_id": inputs["run_id"], "arch": arch, "mode": "full", "revision": sys.argv[3],
        "source_tree": inputs["source_tree"], "source_verified": True, "source_conflict": False,
        "artifact_conflicts": [], "expected": {"musl": names, "glibc": names},
        "profile": "contest", "contest_manifest_sha256": manifest,
        "timing_exclusive": bool(inputs.get("timing_exclusive")),
        "container_id": inputs["container_id"], "image_sha256": inputs["image_sha256"],
        "environment": {"MEM": os.environ.get("MEM"), "SMP": os.environ.get("SMP"),
                        "SNAPSHOT": os.environ.get("SNAPSHOT"),
                        "LTP_PROFILE": os.environ.get("LTP_PROFILE")},
        "build_environment": {"LTP_PROFILE": os.environ.get("LTP_PROFILE"),
                              "RUSTUP_TOOLCHAIN": os.environ.get("RUSTUP_TOOLCHAIN")},
        "elf_sha256": "e" * 64, "runner_sha256": manifest,
        "qemu_command": ["qemu-system-riscv64", "-kernel", "x.elf", "-snapshot"],
        "launch_check": "passed",
    }
    (out / "manifest.json").write_text(json.dumps(payload, indent=2) + "\n")
    raise SystemExit(0)
raise SystemExit(2)
"#####,
    )?;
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

    let policy = json!({
        "version": 1, "profile": "contest",
        "total_time_limit_s": 3600, "ltp_time_limit_s": 1800,
        "safety_margin_s": 60, "approved_by": "reviewer",
    });
    let budget_bytes = serde_json::to_vec(&policy)?;
    let budget = temp.path().join("budget.json");
    fs::write(&budget, &budget_bytes)?;
    let budget_sha = format!("{:x}", Sha256::digest(&budget_bytes));
    let budget_arg = budget.to_string_lossy().into_owned();
    let db = temp.path().join("index.sqlite3");
    let plan = data(&run_env(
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
        &envs,
    )?)?;
    let plan_id = plan["plan_id"].as_str().unwrap().to_owned();
    let output = temp.path().join("serial");
    let output_arg = output.to_string_lossy().into_owned();
    let compared = data(&run_env(
        &repo,
        &db,
        &[
            "contest",
            "compare",
            &plan_id,
            "--budget",
            &budget_arg,
            "--confirm-budget",
            &budget_sha,
            "--output",
            &output_arg,
        ],
        &envs,
    )?)?;
    anyhow::ensure!(compared["verified"] == true, "{compared}");
    anyhow::ensure!(compared["blockers"] == json!([]));
    let serial_report = output.join("contest-report.json");
    let report_arg = serial_report.to_string_lossy().into_owned();
    let verify = data(&run_env(
        &repo,
        &db,
        &[
            "contest",
            "verify",
            &plan_id,
            "--budget",
            &budget_arg,
            "--confirm-budget",
            &budget_sha,
            "--serial-report",
            &report_arg,
        ],
        &envs,
    )?)?;
    anyhow::ensure!(verify["verified"] == true, "{verify}");
    let applied = data(&run_env(
        &repo,
        &db,
        &[
            "contest",
            "apply",
            &plan_id,
            "--budget",
            &budget_arg,
            "--confirm-budget",
            &budget_sha,
            "--serial-report",
            &report_arg,
            "--write",
        ],
        &envs,
    )?)?;
    anyhow::ensure!(applied["verified"] == true && applied["written"] == true);
    anyhow::ensure!(fs::read_to_string(repo.join("runner/contest.txt"))? == "a\nb\nc\n");
    Ok(())
}
