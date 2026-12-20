use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use serde_json::{Value, json};
use tempfile::TempDir;
use xtest::{
    campaign::{Campaign, ExecutionPlan},
    store::RULES,
};

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn write_exec(path: &Path, content: &str) {
    fs::write(path, content).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(root)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn write_json(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn errors_contain(errors: &Value, needle: &str) -> bool {
    errors.as_array().is_some_and(|items| {
        items.iter().any(|item| {
            item.as_str()
                .is_some_and(|message| message.contains(needle))
        })
    })
}

fn write_attempt(
    dir: &Path,
    run_id: &str,
    arch: &str,
    libc: &str,
    cases: &[&str],
    mode: &str,
    runner_replay: bool,
) {
    fs::create_dir_all(dir).unwrap();
    let replay_data = b"archived replay image";
    fs::write(dir.join("replay.img"), replay_data).unwrap();
    fs::write(dir.join("combined.patch"), b"").unwrap();
    let replay = if runner_replay {
        json!({"libc": libc, "cases": cases})
    } else {
        Value::Null
    };
    let mut expected = serde_json::Map::new();
    expected.insert(libc.to_owned(), json!(cases));
    let elf = format!("target/runner/{arch}/kernel.elf");
    let qemu = if arch == "la" {
        "qemu-system-loongarch64"
    } else {
        "qemu-system-riscv64"
    };
    write_json(
        &dir.join("manifest.json"),
        &json!({
            "run_id": run_id, "arch": arch, "mode": mode,
            "revision": "old-rev", "source_tree": "old-tree",
            "source_verified": true, "source_conflict": false,
            "replay": replay.clone(), "expected": Value::Object(expected),
            "patch": "combined.patch", "patch_sha256": sha256_hex(b""),
            "image_sha256": "1".repeat(64),
            "extra_disk_sha256": sha256_hex(replay_data),
            "runner_sha256": "b".repeat(64),
            "runner_source_sha256": "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3",
            "environment": {"SNAPSHOT": "y"}, "launch_check": "passed",
            "elf": elf.clone(), "qemu_command": [qemu, "-snapshot", "-kernel", elf],
            "elf_sha256": "c".repeat(64), "artifact_conflicts": []
        }),
    );
    let mut log = format!("#### OS COMP TEST GROUP START ltp-{libc} ####\n");
    for name in cases {
        log.push_str(&format!(
            "RUN LTP CASE {name}\n{name}.c:1: TPASS: ok\nFAIL LTP CASE {name} : 0\n"
        ));
    }
    log.push_str(&format!("#### OS COMP TEST GROUP END ltp-{libc} ####\n"));
    fs::write(dir.join(format!("{arch}.log")), log).unwrap();
    let mut ltp = serde_json::Map::new();
    ltp.insert(
        libc.to_owned(),
        json!({"expected": cases.len(), "started": cases.len(), "statuses": cases.len(),
            "nonzero": 0, "timeouts": 0}),
    );
    let mut summary = json!({"mode": mode, "complete": true, "host_exit": 0, "errors": [],
        "ltp": Value::Object(ltp)});
    if mode == "runner" {
        summary["guest_status"] = json!([0]);
    }
    write_json(&dir.join("summary.json"), &summary);
    write_json(
        &dir.join("inputs.json"),
        &json!({"arch": arch, "replay": replay}),
    );
}

struct VerifyHarness {
    tmp: TempDir,
    workspace: PathBuf,
    xdg: PathBuf,
}

impl VerifyHarness {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let workspace = tmp.path().join("workspace");
        let xdg = tmp.path().join("xdg");
        fs::create_dir_all(&workspace).unwrap();
        fs::create_dir_all(&xdg).unwrap();
        Self {
            tmp,
            workspace,
            xdg,
        }
    }

    fn verify(&self, directory: &Path, json: bool) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtest"));
        command
            .current_dir(&self.workspace)
            .env("XDG_STATE_HOME", &self.xdg)
            .env_remove("XTEST_TASK")
            .env_remove("XTEST_PARENT_RUN_ID");
        if json {
            command.arg("--json");
        }
        command.arg("verify").arg(directory);
        command.output().unwrap()
    }
}

#[test]
fn verify_passes_read_only_and_reports_boundary() {
    let harness = VerifyHarness::new();
    let attempt = harness.tmp.path().join("attempt-pass");
    write_attempt(
        &attempt,
        "run-pass",
        "rv",
        "musl",
        &["dup", "dup", "other"],
        "runner",
        true,
    );
    let output = harness.verify(&attempt, true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema_version"], json!(1));
    assert_eq!(value["rules"], json!(RULES));
    let data = &value["data"];
    assert_eq!(data["kind"], "attempt");
    assert_eq!(data["verdict"], "pass");
    assert_eq!(data["exit_class"], "success");
    assert_eq!(data["boundary"]["archived_evidence_only"], json!(true));
    assert_eq!(data["boundary"]["current_artifacts_checked"], json!(false));
    assert!(data["first_anomaly"].is_null());
    let verified = &data["attempts"][0];
    assert_eq!(verified["coverage"]["expected"], 3);
    assert_eq!(verified["coverage"]["statuses"], 3);
    assert_eq!(verified["assertions"]["TPASS"], 3);
    assert_eq!(verified["cleanup"], "cleaned");
    assert_eq!(verified["launch"]["status"], "passed");
    assert_eq!(verified["launch"]["snapshot"], json!(true));
    assert_eq!(verified["source"]["verified"], json!(true));
    assert_eq!(verified["disk"]["replay_image"], "matched");
    assert_eq!(verified["runner"]["cleanup_supported"], json!(true));
    assert!(fs::read_dir(&harness.xdg).unwrap().next().is_none());

    let human = stdout(&harness.verify(&attempt, false));
    for needle in [
        "判定：通过",
        "首个异常：无",
        "边界：",
        "断言 TPASS=3 TFAIL=0",
        "清组 已清组",
        "启动 ELF=",
        "快照=是",
        "源码=已验证",
        "replay.img=匹配",
        "Runner=已复核",
    ] {
        assert!(human.contains(needle), "missing `{needle}` in {human}");
    }
}

#[test]
fn verify_never_passes_failure_conflict_partial_coverage_or_missing_evidence() {
    let harness = VerifyHarness::new();
    let failed = harness.tmp.path().join("attempt-fail");
    write_attempt(&failed, "run-fail", "rv", "musl", &["bad"], "runner", true);
    fs::write(
        failed.join("rv.log"),
        "#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE bad\n\
         bad.c:7: TFAIL: boom\nFAIL LTP CASE bad : 33\n\
         #### OS COMP TEST GROUP END ltp-musl ####\n",
    )
    .unwrap();
    let mut summary = read_json(&failed.join("summary.json"));
    summary["ltp"]["musl"]["nonzero"] = json!(1);
    write_json(&failed.join("summary.json"), &summary);
    let output = harness.verify(&failed, true);
    assert_eq!(output.status.code(), Some(2), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    let data = &value["data"];
    assert_eq!(data["verdict"], "fail");
    assert_eq!(data["exit_class"], "test_failure");
    assert_eq!(data["first_anomaly"]["kind"], "assertion_failure");
    assert_eq!(data["first_anomaly"]["location"], "rv.log:3");
    let human = stdout(&harness.verify(&failed, false));
    assert!(
        human.contains("判定：测试失败") && human.contains("rv.log:3"),
        "{human}"
    );

    let missing = harness.tmp.path().join("missing-launch");
    write_attempt(
        &missing,
        "run-missing",
        "rv",
        "musl",
        &["a"],
        "runner",
        true,
    );
    let mut manifest = read_json(&missing.join("manifest.json"));
    manifest["launch_check"] = Value::Null;
    write_json(&missing.join("manifest.json"), &manifest);
    let value: Value = serde_json::from_slice(&harness.verify(&missing, true).stdout).unwrap();
    assert_eq!(value["data"]["verdict"], "incomplete");
    assert_eq!(value["data"]["first_anomaly"]["kind"], "evidence");
    assert!(errors_contain(&value["data"]["errors"], "launch evidence"));

    let conflict = harness.tmp.path().join("replay-conflict");
    write_attempt(
        &conflict,
        "run-conflict",
        "rv",
        "musl",
        &["a"],
        "runner",
        true,
    );
    fs::write(conflict.join("replay.img"), b"tampered").unwrap();
    let value: Value = serde_json::from_slice(&harness.verify(&conflict, true).stdout).unwrap();
    assert_eq!(value["data"]["verdict"], "incomplete");
    assert_eq!(
        value["data"]["attempts"][0]["disk"]["replay_image"],
        "conflict"
    );
    assert!(errors_contain(
        &value["data"]["errors"],
        "replay disk evidence conflict"
    ));

    let unknown = harness.tmp.path().join("runner-unknown");
    write_attempt(
        &unknown,
        "run-unknown",
        "rv",
        "musl",
        &["a"],
        "runner",
        true,
    );
    let mut manifest = read_json(&unknown.join("manifest.json"));
    manifest["runner_sha256"] = Value::Null;
    write_json(&unknown.join("manifest.json"), &manifest);
    let value: Value = serde_json::from_slice(&harness.verify(&unknown, true).stdout).unwrap();
    assert_eq!(value["data"]["verdict"], "incomplete");
    assert_eq!(value["data"]["attempts"][0]["cleanup"], "unknown");

    let partial = harness.tmp.path().join("partial-coverage");
    write_attempt(
        &partial,
        "run-partial",
        "rv",
        "musl",
        &["a", "b"],
        "runner",
        true,
    );
    fs::write(
        partial.join("rv.log"),
        "#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE a\na.c:1: TPASS: ok\n\
         FAIL LTP CASE a : 0\n#### OS COMP TEST GROUP END ltp-musl ####\n",
    )
    .unwrap();
    let mut summary = read_json(&partial.join("summary.json"));
    summary["complete"] = json!(false);
    summary["ltp"]["musl"]["expected"] = json!(2);
    summary["ltp"]["musl"]["started"] = json!(1);
    summary["ltp"]["musl"]["statuses"] = json!(1);
    write_json(&partial.join("summary.json"), &summary);
    let value: Value = serde_json::from_slice(&harness.verify(&partial, true).stdout).unwrap();
    assert_eq!(value["data"]["verdict"], "incomplete");
    assert_eq!(value["data"]["attempts"][0]["coverage"]["expected"], 2);
    assert_eq!(value["data"]["attempts"][0]["coverage"]["started"], 1);
    assert!(errors_contain(
        &value["data"]["errors"],
        "coverage incomplete"
    ));
}

#[test]
fn verify_requires_launch_archive_fields_and_rejects_skips() {
    let harness = VerifyHarness::new();
    let base = harness.tmp.path().join("strict");
    let assert_incomplete = |dir: &Path, needle: &str| {
        let output = harness.verify(dir, true);
        assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["data"]["verdict"], "incomplete", "{needle}: {value}");
        assert!(
            errors_contain(&value["data"]["errors"], needle),
            "{needle}: {value}"
        );
    };

    write_attempt(&base, "strict-run", "rv", "musl", &["a"], "runner", true);
    fs::remove_file(base.join("inputs.json")).unwrap();
    assert_incomplete(&base, "inputs.json");

    write_attempt(&base, "strict-run", "rv", "musl", &["a"], "runner", true);
    let mut manifest = read_json(&base.join("manifest.json"));
    manifest["qemu_command"] = json!(["-snapshot"]);
    write_json(&base.join("manifest.json"), &manifest);
    assert_incomplete(&base, "qemu_command");

    write_attempt(&base, "strict-run", "rv", "musl", &["a"], "runner", true);
    let mut manifest = read_json(&base.join("manifest.json"));
    manifest.as_object_mut().unwrap().remove("patch_sha256");
    write_json(&base.join("manifest.json"), &manifest);
    assert_incomplete(&base, "patch_sha256");

    write_attempt(&base, "strict-run", "rv", "musl", &["a"], "runner", true);
    let mut summary = read_json(&base.join("summary.json"));
    summary.as_object_mut().unwrap().remove("host_exit");
    write_json(&base.join("summary.json"), &summary);
    assert_incomplete(&base, "host_exit");

    write_attempt(&base, "strict-run", "rv", "musl", &["a"], "runner", true);
    let mut summary = read_json(&base.join("summary.json"));
    summary["guest_status"] = json!([1]);
    write_json(&base.join("summary.json"), &summary);
    assert_incomplete(&base, "guest_status");

    for (name, extra) in [("skipped", ""), ("partial-skip", "skip.c:1: TPASS: ok\n")] {
        let dir = harness.tmp.path().join(format!("attempt-{name}"));
        write_attempt(&dir, "skip-run", "rv", "musl", &["skip"], "runner", true);
        fs::write(
            dir.join("rv.log"),
            format!(
                "#### OS COMP TEST GROUP START ltp-musl ####\nRUN LTP CASE skip\n\
                 {extra}skip.c:1: TCONF: skipped\nFAIL LTP CASE skip : 0\n\
                 #### OS COMP TEST GROUP END ltp-musl ####\n"
            ),
        )
        .unwrap();
        let output = harness.verify(&dir, true);
        assert_eq!(output.status.code(), Some(2), "{}", stdout(&output));
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["data"]["verdict"], "fail", "{value}");
        assert_eq!(value["data"]["first_anomaly"]["kind"], "case_outcome");
        assert!(
            value["data"]["first_anomaly"]["location"]
                .as_str()
                .is_some_and(|location| location.starts_with("rv.log:")),
            "{value}"
        );
        assert!(
            value["data"]["first_anomaly"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("跳过")),
            "{value}"
        );
    }
}

fn write_campaign_fixture(
    directory: &Path,
    planned_cases: &[&str],
    assignment_cases: &[&str],
    ordinals: &[usize],
    run_id: &str,
) {
    let plan: ExecutionPlan = serde_json::from_value(json!({
        "version": 1, "mode": "runner", "revision": "old-rev",
        "source_tree": "old-tree", "source_digest": "d".repeat(64),
        "included": [], "patches": [], "snapshot": true,
        "invocations": [{
            "arch": "rv", "image_sha256": "1".repeat(64),
            "container_id": format!("sha256:{}", "a".repeat(64)),
            "resources": {}, "planned_expected": {"musl": planned_cases}
        }]
    }))
    .unwrap();
    let campaign = Campaign::create(directory, "campaign-test".into(), plan).unwrap();
    let assignment: xtest::campaign::Assignment = serde_json::from_value(json!({
        "campaign_id": campaign.id, "plan_id": campaign.plan_id, "number": 1,
        "run_id": run_id, "resume_from": null, "invocation": 0,
        "ordinals": {"musl": ordinals}
    }))
    .unwrap();
    write_json(
        &directory.join("attempts/1.json"),
        &serde_json::to_value(&assignment).unwrap(),
    );
    let attempt_dir = directory.join(run_id);
    write_attempt(
        &attempt_dir,
        run_id,
        "rv",
        "musl",
        assignment_cases,
        "runner",
        true,
    );
    let mut manifest = read_json(&attempt_dir.join("manifest.json"));
    manifest["container_id"] = json!(format!("sha256:{}", "a".repeat(64)));
    manifest["resources"] = json!({});
    manifest["campaign_attempt"] = serde_json::to_value(&assignment).unwrap();
    write_json(&attempt_dir.join("manifest.json"), &manifest);
}

#[test]
fn verify_campaign_requires_complete_plan_coverage() {
    let harness = VerifyHarness::new();
    let complete = harness.tmp.path().join("campaign-complete");
    write_campaign_fixture(&complete, &["a", "b"], &["a", "b"], &[1, 2], "run-complete");
    let output = harness.verify(&complete, true);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["data"]["kind"], "campaign");
    assert_eq!(value["data"]["verdict"], "pass");
    assert_eq!(value["data"]["coverage"]["statuses"], 2);
    assert_eq!(value["data"]["attempts"][0]["number"], 1);

    let partial = harness.tmp.path().join("campaign-partial");
    write_campaign_fixture(&partial, &["a", "b"], &["a"], &[1], "run-partial");
    let output = harness.verify(&partial, true);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["data"]["kind"], "campaign");
    assert_eq!(value["data"]["verdict"], "incomplete");
    assert_eq!(value["data"]["coverage"]["started"], 1);
    assert_eq!(value["data"]["attempts"][0]["verdict"], "pass");
    assert!(errors_contain(
        &value["data"]["errors"],
        "campaign coverage incomplete"
    ));
}

const FAKE_CONTAINER: &str = r#"#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --print-image ]]; then echo "starryos-dev:test"; exit 0; fi
exec "$@"
"#;

const FAKE_FULL_RUN: &str = r#####"import hashlib, json, os, sys
from pathlib import Path

if len(sys.argv) == 3 and sys.argv[1] == "--plan":
    print(json.dumps({"musl": ["dup", "dup", "other"], "glibc": ["dup", "dup", "other"]}), flush=True)
    raise SystemExit(0)

if len(sys.argv) == 5 and sys.argv[1] == "--run":
    arch, revision, container = sys.argv[2:]
    out = Path(os.environ.get("CONTAINER_TEST_RESULTS_DIR") or "/test-results")
    inputs = json.loads((out / "inputs.json").read_text())
    if call_log := os.environ.get("FAKE_REPLAY_CALL_LOG"):
        with open(call_log, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({"arch": arch, "revision": revision, "inputs": inputs}) + "\n")
    replay = inputs["replay"]
    libc, names = replay["libc"], replay["cases"]
    replay_data = b"fresh replay image"
    (out / "replay.img").write_bytes(replay_data)
    lines = [f"#### OS COMP TEST GROUP START ltp-{libc} ####"]
    for name in names:
        lines += [f"RUN LTP CASE {name}", f"{name}.c:1: TPASS: ok", f"FAIL LTP CASE {name} : 0"]
    lines.append(f"#### OS COMP TEST GROUP END ltp-{libc} ####")
    (out / f"{arch}.log").write_text("\n".join(lines) + "\n")
    patch = (out / "combined.patch").read_bytes()
    manifest = {
        "run_id": inputs["run_id"], "revision": revision, "source_tree": inputs["source_tree"],
        "arch": arch, "mode": "runner", "expected": inputs["planned_expected"], "replay": replay,
        "container_id": inputs["container_id"], "resources": inputs["resources"],
        "image_sha256": inputs["image_sha256"], "campaign_attempt": inputs.get("campaign_attempt"),
        "extra_disk_sha256": hashlib.sha256(replay_data).hexdigest(),
        "runner_sha256": "b" * 64,
        "runner_source_sha256": "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3",
        "environment": {"SNAPSHOT": "y"}, "launch_check": "passed",
        "elf": f"target/runner/{arch}/kernel.elf",
        "qemu_command": [
            "qemu-system-riscv64" if arch == "rv" else "qemu-system-loongarch64",
            "-snapshot", "-kernel", f"target/runner/{arch}/kernel.elf",
        ],
        "elf_sha256": "c" * 64, "artifact_conflicts": [],
        "patch": "combined.patch", "patch_sha256": hashlib.sha256(patch).hexdigest(),
        "source_verified": True, "source_conflict": False,
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2))
    ltp = {libc: {"expected": len(names), "started": len(names), "statuses": len(names), "nonzero": 0, "timeouts": 0}}
    (out / "summary.json").write_text(json.dumps({
        "mode": "runner", "complete": True, "host_exit": 0, "guest_status": [0], "errors": [], "ltp": ltp,
    }, indent=2))
    raise SystemExit(0)

raise SystemExit(2)
"#####;

struct ReplayHarness {
    tmp: TempDir,
    repo: PathBuf,
    bin: PathBuf,
    xdg: PathBuf,
    resources: PathBuf,
}

impl ReplayHarness {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("repo");
        let bin = tmp.path().join("bin");
        let xdg = tmp.path().join("xdg");
        fs::create_dir_all(repo.join("scripts")).unwrap();
        fs::create_dir_all(repo.join("testdata")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&xdg).unwrap();
        write_exec(&repo.join("scripts/container.sh"), FAKE_CONTAINER);
        fs::write(repo.join("scripts/full_run.py"), FAKE_FULL_RUN).unwrap();
        fs::write(
            repo.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"test\"\n",
        )
        .unwrap();
        fs::write(repo.join(".gitignore"), "*.img\ntarget/\n").unwrap();
        fs::write(repo.join("testdata/sdcard-rv.img"), b"fake rv image").unwrap();
        fs::write(repo.join("testdata/sdcard-la.img"), b"fake la image").unwrap();
        write_exec(
            &bin.join("docker"),
            &format!("#!/usr/bin/env bash\necho 'sha256:{}'\n", "a".repeat(64)),
        );
        git(&repo, &["init", "-q"]);
        git(&repo, &["config", "user.email", "xtest@example.invalid"]);
        git(&repo, &["config", "user.name", "xtest"]);
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "fixture"]);
        let resources = tmp.path().join("xtest-resources");
        Self {
            tmp,
            repo,
            bin,
            xdg,
            resources,
        }
    }

    fn xtest(&self, args: &[&str], envs: &[(&str, &str)]) -> Output {
        let path = format!(
            "{}:{}",
            self.bin.display(),
            env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtest"));
        command
            .current_dir(&self.repo)
            .args(args)
            .env("PATH", path)
            .env("XDG_STATE_HOME", &self.xdg)
            .env("XTEST_RESOURCE_DIR", &self.resources)
            .env("TEST_MIN_MEM_GIB", "0.001")
            .env("FULL_TIMEOUT", "30")
            .env("MEM", "1G")
            .env("SMP", "1")
            .env_remove("XTEST_TASK")
            .env_remove("XTEST_PARENT_RUN_ID")
            .env_remove("HOSTFWD_PORT")
            .env_remove("TEST_RESUME_FROM")
            .env_remove("FAKE_REPLAY_CALL_LOG");
        for (key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
    }
}

#[test]
fn replay_uses_extracted_request_and_current_worktree_source() {
    let harness = ReplayHarness::new();
    let original = harness.tmp.path().join("original-attempt");
    write_attempt(
        &original,
        "old-run",
        "rv",
        "musl",
        &["dup", "dup", "other"],
        "runner",
        true,
    );
    let old_patch = b"OLD-PATCH-SHOULD-NOT-BE-USED";
    fs::write(original.join("combined.patch"), old_patch).unwrap();
    let mut manifest = read_json(&original.join("manifest.json"));
    manifest["patch_sha256"] = json!(sha256_hex(old_patch));
    write_json(&original.join("manifest.json"), &manifest);

    let input_name = "new-input.txt";
    fs::write(
        harness.repo.join(input_name),
        b"CURRENT-INPUT-SHOULD-BE-IN-SNAPSHOT\n",
    )
    .unwrap();
    let results = harness.tmp.path().join("replay-results");
    let call_log = harness.tmp.path().join("calls.jsonl");
    let output = harness.xtest(
        &[
            "--json",
            "replay",
            original.to_str().unwrap(),
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "--input",
            input_name,
        ],
        &[("FAKE_REPLAY_CALL_LOG", call_log.to_str().unwrap())],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema_version"], json!(1));
    assert_eq!(value["rules"], json!(RULES));
    assert_eq!(value["data"]["mode"], "runner");
    assert_eq!(value["data"]["exit_class"], "success");
    let attempt = &value["data"]["attempts"][0];
    assert_eq!(attempt["arch"], "rv");
    assert_eq!(attempt["libc"], "musl");
    let names: Vec<&str> = attempt["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["dup", "dup", "other"]);

    let calls: Vec<Value> = fs::read_to_string(&call_log)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(calls.len(), 1);
    let call = &calls[0];
    assert_eq!(call["arch"], "rv");
    let head = Command::new("git")
        .current_dir(&harness.repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert_eq!(call["revision"], stdout(&head).trim());
    assert_eq!(
        call["inputs"]["replay"],
        json!({"libc": "musl", "cases": ["dup", "dup", "other"]})
    );
    assert_eq!(call["inputs"]["patches"], json!([]));
    assert_eq!(call["inputs"]["included"], json!([input_name]));
    assert!(call["inputs"].get("worktree").is_none());

    let attempt_path = PathBuf::from(attempt["path"].as_str().unwrap());
    let new_patch = fs::read(attempt_path.join("combined.patch")).unwrap();
    let new_patch = String::from_utf8_lossy(&new_patch);
    assert!(!new_patch.contains("OLD-PATCH"));
    assert!(new_patch.contains("CURRENT-INPUT-SHOULD-BE-IN-SNAPSHOT"));
    let verified = harness.xtest(&["--json", "verify", attempt_path.to_str().unwrap()], &[]);
    assert_eq!(verified.status.code(), Some(0), "{}", stdout(&verified));
    let verified_value: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(verified_value["data"]["verdict"], "pass");
}

#[test]
fn replay_rejects_missing_or_mismatched_originals_and_campaign_roots() {
    let harness = ReplayHarness::new();
    let campaign_root = harness.tmp.path().join("campaign-root");
    fs::create_dir_all(&campaign_root).unwrap();
    fs::write(campaign_root.join("campaign.json"), b"{}").unwrap();
    let output = harness.xtest(&["--json", "replay", campaign_root.to_str().unwrap()], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["data"]["mode"], "replay");
    assert_eq!(value["data"]["exit_class"], "infrastructure_failure");
    assert!(errors_contain(&value["data"]["errors"], "Campaign root"));

    let fixture = harness.tmp.path().join("original");
    write_attempt(&fixture, "run", "rv", "musl", &["other"], "runner", true);
    fs::remove_file(fixture.join("inputs.json")).unwrap();
    let output = harness.xtest(&["--json", "replay", fixture.to_str().unwrap()], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(errors_contain(&value["data"]["errors"], "inputs.json"));
    let manifest = read_json(&fixture.join("manifest.json"));
    write_json(
        &fixture.join("inputs.json"),
        &json!({"arch": "la", "replay": manifest["replay"].clone()}),
    );
    let output = harness.xtest(&["--json", "replay", fixture.to_str().unwrap()], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(errors_contain(
        &value["data"]["errors"],
        "does not match manifest arch"
    ));

    let mismatch = harness.tmp.path().join("mismatch");
    write_attempt(
        &mismatch,
        "run",
        "rv",
        "musl",
        &["dup", "other"],
        "runner",
        true,
    );
    let mut manifest = read_json(&mismatch.join("manifest.json"));
    manifest["replay"]["cases"] = json!(["dup"]);
    write_json(&mismatch.join("manifest.json"), &manifest);
    let output = harness.xtest(&["--json", "replay", mismatch.to_str().unwrap()], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(errors_contain(&value["data"]["errors"], "replay rejected"));
}
