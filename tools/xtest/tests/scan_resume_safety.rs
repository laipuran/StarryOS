use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use serde_json::{Value, json};
use tempfile::TempDir;
use xtest::store::RULES;

struct Harness {
    _tmp: TempDir,
    root: PathBuf,
    results: PathBuf,
    resources: PathBuf,
    bin: PathBuf,
    kernels: PathBuf,
    qemu_log: PathBuf,
    container_log: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("repo");
        let results = tmp.path().join("results");
        let bin = tmp.path().join("bin");
        let kernels = tmp.path().join("kernels");
        fs::create_dir_all(root.join("scripts")).unwrap();
        fs::create_dir_all(root.join("testdata")).unwrap();
        fs::create_dir_all(&results).unwrap();
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&kernels).unwrap();

        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts");
        fs::write(
            root.join("scripts/run-contest.sh"),
            fs::read(source.join("run-contest.sh")).unwrap(),
        )
        .unwrap();
        fs::write(root.join("scripts/task-lock.sh"), "# test stub\n").unwrap();
        fs::write(
            root.join("scripts/full_run.py"),
            "import sys\nraise SystemExit(0)\n",
        )
        .unwrap();
        write_executable(
            &root.join("scripts/container.sh"),
            r#"#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --print-image ]]; then
    echo "starryos-dev:test"
    exit 0
fi
printf '%s\n' "$*" >> "$FAKE_CONTAINER_LOG"
out_dir=${CONTAINER_TEST_RESULTS_DIR:-}
args=()
for arg in "$@"; do
    arg=${arg//\/test-results/$out_dir}
    arg=${arg//\/workspace\/starryos/$FAKE_REPO_ROOT}
    args+=("$arg")
done
exec "${args[@]}"
"#,
        );
        write_executable(
            &root.join("scripts/test-shards.py"),
            r#"#!/usr/bin/env python3
import json, os, signal, sys
from pathlib import Path

out = Path(os.environ["CONTAINER_TEST_RESULTS_DIR"])
kernels = Path(os.environ["FAKE_KERNEL_DIR"])
args = sys.argv[1:]

def listing():
    return {
        "/musl": ["plain_testcode.sh"],
        "/glibc": ["plain_testcode.sh"],
        "/musl/ltp/testcases/bin": ["open10"],
        "/glibc/ltp/testcases/bin": ["open10"],
    }

if args[0] == "--listing":
    if sig := os.environ.get("FAKE_LISTING_SIGNAL"):
        os.kill(os.getppid(), getattr(signal, sig))
    print(json.dumps({arch: listing() for arch in args[1:]}), flush=True)
elif args[0] == "--build":
    if noise := os.environ.get("FAKE_SHARD_PROCESS_OUTPUT"):
        print(f"build-stdout:{noise}", flush=True)
        print(f"build-stderr:{noise}", file=sys.stderr, flush=True)
    if fail := os.environ.get("FAKE_BUILD_EXIT"):
        raise SystemExit(int(fail))
    path = out / "manifest.json"
    manifest = json.loads(path.read_text(encoding="utf-8"))
    for arch in args[1:]:
        manifest["builds"][arch] = {
            "elf": str(kernels / f"{arch}.elf"),
            "elf_sha256": "0" * 64,
            "image_sha256": "0" * 64,
            "qemu_version": "fake",
        }
    path.write_text(json.dumps(manifest), encoding="utf-8")
elif args[0] == "--finish":
    if fail := os.environ.get("FAKE_FINISH_EXIT"):
        raise SystemExit(int(fail))
    path = out / "manifest.json"
    manifest = json.loads(path.read_text(encoding="utf-8"))
    manifest["artifact_conflicts"] = []
    path.write_text(json.dumps(manifest), encoding="utf-8")
else:
    raise SystemExit(2)
"#,
        );
        for arch in ["rv", "la"] {
            fs::write(kernels.join(format!("{arch}.elf")), b"elf").unwrap();
            fs::write(root.join(format!("testdata/sdcard-{arch}.img")), b"disk").unwrap();
        }

        write_executable(
            &bin.join("docker"),
            "#!/bin/sh\necho sha256:0000000000000000000000000000000000000000000000000000000000000000\n",
        );
        for qemu in ["qemu-system-riscv64", "qemu-system-loongarch64"] {
            write_executable(
                &bin.join(qemu),
                r#"#!/usr/bin/env bash
if [[ ${1:-} == --version ]]; then
    echo "QEMU fake 1.0"
    exit 0
fi
if [[ -n ${FAKE_QEMU_SLEEP:-} ]]; then
    sleep "$FAKE_QEMU_SLEEP"
fi
if [[ -n ${FAKE_QEMU_PROCESS_OUTPUT:-} ]]; then
    echo "qemu-stdout:$FAKE_QEMU_PROCESS_OUTPUT"
    echo "qemu-stderr:$FAKE_QEMU_PROCESS_OUTPUT" >&2
fi
printf '%q ' "$@" >> "$FAKE_QEMU_LOG"
printf '\n' >> "$FAKE_QEMU_LOG"
selector=
previous=
for arg in "$@"; do
    if [[ $previous == -append && $arg == starryos.test=* ]]; then
        selector=${arg#starryos.test=}
    fi
    previous=$arg
done
if [[ $selector == ltp-batch:* ]]; then
    rest=${selector#ltp-batch:}
    cases=${rest#*:}
    IFS=',' read -r -a names <<< "$cases"
    for name in "${names[@]}"; do
        printf 'RUN LTP CASE %s\n' "$name"
        printf 'END LTP CASE %s : 0\n' "$name"
    done
fi
exit "${FAKE_QEMU_EXIT:-0}"
"#,
            );
        }

        git(&root, &["init", "-q"]);
        git(&root, &["config", "user.email", "test@example.com"]);
        git(&root, &["config", "user.name", "Test"]);
        git(&root, &["config", "commit.gpgsign", "false"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "initial"]);

        Self {
            qemu_log: tmp.path().join("qemu.log"),
            container_log: tmp.path().join("container.log"),
            resources: tmp.path().join("xtest-resources"),
            _tmp: tmp,
            root,
            results,
            bin,
            kernels,
        }
    }

    fn run(&self, args: &[&str], snapshot: Option<&str>) -> Output {
        self.run_env(args, snapshot, &[])
    }

    fn run_env(&self, args: &[&str], snapshot: Option<&str>, envs: &[(&str, &str)]) -> Output {
        let path = format!(
            "{}:{}",
            self.bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new(env!("CARGO_BIN_EXE_xtest"));
        command
            .current_dir(&self.root)
            .args(args)
            .env("PATH", path)
            .env("FAKE_CONTAINER_LOG", &self.container_log)
            .env("FAKE_QEMU_LOG", &self.qemu_log)
            .env("FAKE_KERNEL_DIR", &self.kernels)
            .env("FAKE_REPO_ROOT", &self.root)
            .env("XTEST_PARENT_RUN_ID", "")
            .env("XTEST_RESOURCE_DIR", &self.resources)
            .env("TEST_MIN_MEM_GIB", "0.001")
            .env_remove("SNAPSHOT")
            .env_remove("FAKE_QEMU_EXIT")
            .env_remove("FAKE_LISTING_SIGNAL")
            .env_remove("FAKE_BUILD_EXIT")
            .env_remove("FAKE_FINISH_EXIT")
            .env_remove("FAKE_SHARD_PROCESS_OUTPUT")
            .env_remove("FAKE_QEMU_SLEEP")
            .env_remove("FAKE_QEMU_PROCESS_OUTPUT")
            .env_remove("XTEST_HEARTBEAT_INTERVAL_SECS")
            .env_remove("TEST_RESUME_FROM");
        for (key, value) in envs {
            command.env(key, value);
        }
        if let Some(snapshot) = snapshot {
            command.env("SNAPSHOT", snapshot);
        }
        command.output().unwrap()
    }

    fn qemu_launches(&self) -> Vec<String> {
        fs::read_to_string(&self.qemu_log)
            .unwrap_or_default()
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect()
    }

    fn container_calls(&self) -> usize {
        fs::read_to_string(&self.container_log)
            .unwrap_or_default()
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count()
    }

    fn evidence_dirs(&self) -> Vec<PathBuf> {
        let mut dirs: Vec<_> = fs::read_dir(&self.results)
            .unwrap()
            .filter_map(|entry| {
                let path = entry.unwrap().path();
                path.is_dir().then_some(path)
            })
            .collect();
        dirs.sort();
        dirs
    }
}

fn write_executable(path: &Path, content: &str) {
    fs::write(path, content).unwrap();
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn assert_success(output: &Output, context: &str) {
    assert!(
        output.status.success(),
        "{context}: status={}\nstdout={}\nstderr={}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_failure(output: &Output, context: &str) {
    assert!(
        !output.status.success(),
        "{context}: unexpectedly succeeded\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn validate_with_jq(text: &str) {
    use std::io::Write as _;
    let Ok(mut child) = Command::new("jq")
        .args(["-e", "."])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
    else {
        return;
    };
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes()).unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "jq rejected JSON: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn json_document(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(!text.contains('\x1b'), "stdout contains ANSI: {text}");
    validate_with_jq(&text);
    for marker in [
        "Evidence:",
        "证据目录：",
        "没有未完成任务",
        "开始分片",
        "扫描覆盖：",
    ] {
        assert!(
            !text.contains(marker),
            "stdout contains human marker `{marker}`: {text}"
        );
    }
    let value: Value = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("stdout is not one JSON document: {error}\n{text}"));
    assert_eq!(value["schema_version"], json!(1), "{text}");
    assert_eq!(value["rules"], json!(RULES), "{text}");
    assert!(value["data"].is_object(), "{text}");
    value
}

#[test]
fn missing_csv_rows_are_unknown_not_complete() {
    let harness = Harness::new();
    let results = harness.results.to_str().unwrap();
    let source_tree = git(&harness.root, &["rev-parse", "HEAD^{tree}"]);
    let missing_dir = harness.results.join("missing-plan");
    fs::create_dir(&missing_dir).unwrap();
    let requests: Vec<serde_json::Value> = (0..100)
        .map(|index| {
            serde_json::json!({
                "arch": "rv",
                "selector": "musl:plain_testcode.sh",
                "log": format!("rv-script-{:04}.log", index + 1),
                "recovery_of": "",
            })
        })
        .collect();
    let old_manifest = serde_json::json!({
        "run_id": "plan-100",
        "mode": "shards",
        "source_tree": source_tree,
        "container_id": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        "source_conflict": false,
        "artifact_conflicts": [],
        "requests": requests,
    });
    fs::write(
        missing_dir.join("manifest.json"),
        serde_json::to_vec_pretty(&old_manifest).unwrap(),
    )
    .unwrap();
    let mut csv_text = String::from(
        "arch,selector,status,return_code,duration_s,log,recovery_of,ltp_outcomes,ltp_errors\n",
    );
    for index in 0..80 {
        csv_text.push_str(&format!(
            "rv,musl:plain_testcode.sh,finished,0,1.0,rv-script-{:04}.log,,,\n",
            index + 1
        ));
    }
    let missing_csv = missing_dir.join("results.csv");
    fs::write(&missing_csv, csv_text).unwrap();
    let missing = harness.run(
        &[
            "resume",
            missing_csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_failure(&missing, "resume with missing CSV rows");
    let stderr = String::from_utf8_lossy(&missing.stderr);
    assert!(
        stderr.contains("unknown") || stderr.contains("missing"),
        "expected unknown/missing diagnostic, got: {stderr}"
    );
    assert!(
        !String::from_utf8_lossy(&missing.stdout).contains("没有未完成任务"),
        "missing rows were treated as complete: {}",
        String::from_utf8_lossy(&missing.stdout)
    );
    assert!(
        String::from_utf8_lossy(&missing.stdout).contains("恢复被拒绝"),
        "{}",
        String::from_utf8_lossy(&missing.stdout)
    );
    assert!(harness.qemu_launches().is_empty());

    let missing_json = harness.run(
        &[
            "--json",
            "resume",
            missing_csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_eq!(missing_json.status.code(), Some(1));
    let document = json_document(&missing_json);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("resume"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("missing") || text.contains("unknown"))
            })),
        "{data}"
    );
    assert!(
        data["evidence"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_dir()),
        "{data}"
    );
    assert_eq!(data["requests"].as_array().unwrap().len(), 100);
    assert_eq!(
        data["source_results_csv"],
        json!(missing_csv.canonicalize().unwrap().display().to_string())
    );
    assert!(
        String::from_utf8_lossy(&missing_json.stderr).contains("refusing unsafe resume"),
        "{}",
        String::from_utf8_lossy(&missing_json.stderr)
    );
    assert!(harness.qemu_launches().is_empty());
}

#[test]
fn json_scan_resume_and_explicit_selection_emit_structured_documents() {
    let harness = Harness::new();
    let results = harness.results.to_str().unwrap();
    let scan = harness.run(
        &[
            "--json",
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_eq!(
        scan.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&scan.stdout),
        String::from_utf8_lossy(&scan.stderr)
    );
    let document = json_document(&scan);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("scan"));
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    assert_eq!(data["errors"], json!([]));
    assert_eq!(data["no_unfinished_shards"], json!(false));
    assert!(data["plan_id"].is_null());
    let run_id = data["run_id"].as_str().expect("scan run id");
    assert_eq!(run_id.len(), 32);
    let evidence = PathBuf::from(data["evidence"].as_str().expect("scan evidence"));
    assert!(evidence.is_dir());
    assert!(evidence.starts_with(harness.results.canonicalize().unwrap()));
    assert!(data["summary"].as_str().is_some_and(|text| {
        text.contains("selected_shards=") && text.contains("results_csv=")
    }));
    assert!(
        data["summary_path"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_file())
    );
    assert!(
        data["results_csv"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_file())
    );
    assert!(
        data["manifest_path"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_file())
    );
    let requests = data["requests"].as_array().unwrap();
    assert!(!requests.is_empty());
    for request in requests {
        assert!(request["arch"].as_str().is_some());
        assert!(request["selector"].as_str().is_some());
        assert!(request["log"].as_str().is_some());
        assert!(request["recovery_of"].is_string());
    }
    let shards = data["shards"].as_array().unwrap();
    assert_eq!(shards.len(), requests.len());
    let ltp_shard = shards
        .iter()
        .find(|shard| shard["selector"] == json!("ltp-batch:musl:open10"))
        .expect("LTP shard");
    assert_eq!(ltp_shard["arch"], json!("rv"));
    assert_eq!(ltp_shard["status"], json!("finished"));
    assert_eq!(ltp_shard["return_code"], json!(0));
    assert_eq!(ltp_shard["recovery_of"], json!(""));
    assert_eq!(ltp_shard["ltp_outcomes"], json!([0]));
    assert_eq!(ltp_shard["ltp_errors"], json!(""));
    assert_eq!(ltp_shard["errors"], json!([]));
    let log = ltp_shard["log"].as_str().unwrap();
    assert!(evidence.join(log).is_file());
    assert_eq!(
        ltp_shard["log_path"],
        json!(evidence.join(log).display().to_string())
    );
    let script_shard = shards
        .iter()
        .find(|shard| shard["selector"] == json!("musl:plain_testcode.sh"))
        .expect("script shard");
    assert_eq!(script_shard["status"], json!("finished"));
    assert_eq!(script_shard["ltp_outcomes"], json!(null));
    assert_eq!(script_shard["ltp_errors"], json!(""));
    for shard in shards {
        for key in [
            "arch",
            "selector",
            "status",
            "return_code",
            "log",
            "recovery_of",
            "ltp_outcomes",
            "ltp_errors",
            "errors",
        ] {
            assert!(shard.get(key).is_some(), "missing {key}: {shard}");
        }
    }
    let scan_err = String::from_utf8_lossy(&scan.stderr);
    assert!(scan_err.contains("证据目录："), "{scan_err}");
    assert!(
        scan_err.contains("扫描覆盖：结果记录 4/4 个计划分片"),
        "{scan_err}"
    );
    assert!(
        scan_err.contains("完成 4 个，失败 0 个，未运行 0 个"),
        "{scan_err}"
    );
    assert!(scan_err.contains("过程日志："), "{scan_err}");
    assert!(!scan_err.contains("architectures=rv"), "{scan_err}");
    assert!(!scan_err.contains("selected_shards="), "{scan_err}");

    // Resume from the scanned CSV after making one script unfinished.
    let csv = evidence.join("results.csv");
    let original = fs::read_to_string(&csv).unwrap();
    let mut changed = false;
    let updated: Vec<String> = original
        .lines()
        .map(|line| {
            if line.starts_with("rv,musl:plain_testcode.sh,") {
                changed = true;
                let mut fields: Vec<&str> = line.split(',').collect();
                fields[2] = "not_run_resource_guard";
                fields[3] = "";
                fields[4] = "0";
                fields.join(",")
            } else {
                line.to_owned()
            }
        })
        .collect();
    assert!(changed);
    fs::write(&csv, updated.join("\n") + "\n").unwrap();
    let resume = harness.run(
        &[
            "--json",
            "resume",
            csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_eq!(
        resume.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&resume.stdout),
        String::from_utf8_lossy(&resume.stderr)
    );
    let document = json_document(&resume);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("resume"));
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    assert_eq!(data["no_unfinished_shards"], json!(false));
    assert_eq!(data["resumed_from"], json!(run_id));
    assert_eq!(
        data["source_results_csv"],
        json!(csv.canonicalize().unwrap().display().to_string())
    );
    let resume_evidence = PathBuf::from(data["evidence"].as_str().unwrap());
    assert!(resume_evidence.is_dir());
    assert_ne!(resume_evidence, evidence);
    let requests = data["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0]["arch"], json!("rv"));
    assert_eq!(requests[0]["selector"], json!("musl:plain_testcode.sh"));
    assert_eq!(requests[0]["recovery_of"], json!(""));
    let shards = data["shards"].as_array().unwrap();
    assert_eq!(shards.len(), 1);
    assert_eq!(shards[0]["status"], json!("finished"));
    assert_eq!(shards[0]["return_code"], json!(0));
    assert!(
        resume_evidence
            .join(shards[0]["log"].as_str().unwrap())
            .is_file()
    );
    let resume_err = String::from_utf8_lossy(&resume.stderr);
    assert!(resume_err.contains("证据目录："), "{resume_err}");
    assert!(
        resume_err.contains("恢复覆盖：结果记录 1/1 个计划分片"),
        "{resume_err}"
    );
    assert!(
        resume_err.contains("完成 1 个，失败 0 个，未运行 0 个"),
        "{resume_err}"
    );

    // A second resume from the already complete CSV has no unfinished shards.
    let resume_run_id = data["run_id"].as_str().unwrap().to_owned();
    let resume_csv = resume_evidence.join("results.csv");
    let no_unfinished = harness.run(
        &[
            "--json",
            "resume",
            resume_csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_eq!(
        no_unfinished.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&no_unfinished.stdout),
        String::from_utf8_lossy(&no_unfinished.stderr)
    );
    let document = json_document(&no_unfinished);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("resume"));
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    assert_eq!(data["no_unfinished_shards"], json!(true));
    assert_eq!(data["run_id"], json!(null));
    assert_eq!(data["resumed_from"], json!(resume_run_id));
    assert_eq!(data["requests"], json!([]));
    assert_eq!(data["shards"], json!([]));
    assert_eq!(
        data["source_results_csv"],
        json!(resume_csv.canonicalize().unwrap().display().to_string())
    );
    assert!(
        data["evidence"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_dir())
    );
    assert!(
        String::from_utf8_lossy(&no_unfinished.stderr).contains("没有未完成任务，无需恢复"),
        "{}",
        String::from_utf8_lossy(&no_unfinished.stderr)
    );

    // Explicit filename + --libc selection resolves to one LTP request.
    let selected_results = harness._tmp.path().join("selected-results");
    let selected = harness.run(
        &[
            "--json",
            "scan",
            "rv",
            "--libc",
            "musl",
            "-j",
            "1",
            "--results-dir",
            selected_results.to_str().unwrap(),
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
            "open10",
        ],
        None,
    );
    assert_eq!(
        selected.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&selected.stdout),
        String::from_utf8_lossy(&selected.stderr)
    );
    let document = json_document(&selected);
    let data = &document["data"];
    let requests = data["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0]["arch"], json!("rv"));
    assert_eq!(requests[0]["selector"], json!("ltp-batch:musl:open10"));
    let shards = data["shards"].as_array().unwrap();
    assert_eq!(shards.len(), 1);
    assert_eq!(shards[0]["selector"], json!("ltp-batch:musl:open10"));
    assert_eq!(shards[0]["ltp_outcomes"], json!([0]));
}

#[test]
fn json_scan_failure_reports_shard_status_and_exit_code() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("failed-results");
    let scan = harness.run_env(
        &[
            "--json",
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results.to_str().unwrap(),
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
        &[("FAKE_QEMU_EXIT", "3")],
    );
    assert_eq!(
        scan.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&scan.stdout),
        String::from_utf8_lossy(&scan.stderr)
    );
    let document = json_document(&scan);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("scan"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("shard_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| !errors.is_empty()),
        "{data}"
    );
    let shards = data["shards"].as_array().unwrap();
    assert!(!shards.is_empty());
    for shard in shards {
        assert_eq!(shard["status"], json!("finished"));
        assert_eq!(shard["return_code"], json!(3));
        assert!(
            shard["errors"].as_array().is_some_and(|errors| errors
                .iter()
                .any(|error| error.as_str().is_some_and(|text| text.contains("3")))),
            "{shard}"
        );
    }
    let stderr = String::from_utf8_lossy(&scan.stderr);
    assert!(stderr.contains("证据目录："), "{stderr}");
    assert!(stderr.contains("失败分片："), "{stderr}");
    assert!(stderr.contains("状态 finished，返回码 3"), "{stderr}");
    assert!(stderr.contains("失败 4 个"), "{stderr}");
}

#[test]
fn json_scan_classifies_cancel_infrastructure_and_shard_priority() {
    let harness = Harness::new();
    let scan_args = |results: &Path| {
        vec![
            "--json".to_owned(),
            "scan".to_owned(),
            "rv".to_owned(),
            "-j".to_owned(),
            "1".to_owned(),
            "--results-dir".to_owned(),
            results.display().to_string(),
            "--timeout".to_owned(),
            "10".to_owned(),
            "--ltp-timeout".to_owned(),
            "10".to_owned(),
        ]
    };
    let run = |results: &Path, envs: &[(&str, &str)]| {
        let args = scan_args(results);
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        harness.run_env(&borrowed, None, envs)
    };

    let cancelled_results = harness._tmp.path().join("scan-cancel-results");
    let cancelled = run(&cancelled_results, &[("FAKE_LISTING_SIGNAL", "SIGTERM")]);
    assert_eq!(
        cancelled.status.code(),
        Some(143),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&cancelled.stdout),
        String::from_utf8_lossy(&cancelled.stderr)
    );
    let document = json_document(&cancelled);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("scan"));
    assert_eq!(data["exit_code"], json!(143));
    assert_eq!(data["exit_class"], json!("cancelled"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("interrupted")))),
        "{data}"
    );
    assert!(harness.qemu_launches().is_empty());

    let build_results = harness._tmp.path().join("scan-build-results");
    let build_failed = run(&build_results, &[("FAKE_BUILD_EXIT", "7")]);
    assert_eq!(
        build_failed.status.code(),
        Some(7),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&build_failed.stdout),
        String::from_utf8_lossy(&build_failed.stderr)
    );
    let document = json_document(&build_failed);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(7));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("shard build failed")))),
        "{data}"
    );

    let finish_results = harness._tmp.path().join("scan-finish-results");
    let finish_failed = run(&finish_results, &[("FAKE_FINISH_EXIT", "5")]);
    assert_eq!(
        finish_failed.status.code(),
        Some(2),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&finish_failed.stdout),
        String::from_utf8_lossy(&finish_failed.stderr)
    );
    let document = json_document(&finish_failed);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(2));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("shard finish failed")))),
        "{data}"
    );

    // Infrastructure failure (finish) dominates a started shard failure, while
    // preserving the earlier nonzero exit code.
    let priority_results = harness._tmp.path().join("scan-priority-results");
    let both = run(
        &priority_results,
        &[("FAKE_QEMU_EXIT", "3"), ("FAKE_FINISH_EXIT", "1")],
    );
    assert_eq!(
        both.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&both.stdout),
        String::from_utf8_lossy(&both.stderr)
    );
    let document = json_document(&both);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["shards"]
            .as_array()
            .is_some_and(|shards| !shards.is_empty()
                && shards.iter().all(|shard| shard["return_code"] == json!(3))),
        "{data}"
    );
}

#[test]
fn json_resume_rejects_legacy_and_conflicting_evidence() {
    let harness = Harness::new();
    let results = harness.results.to_str().unwrap();
    let legacy_dir = harness.results.join("legacy-json");
    fs::create_dir(&legacy_dir).unwrap();
    let legacy_csv = legacy_dir.join("results.csv");
    fs::write(
        &legacy_csv,
        "arch,selector,status,return_code,duration_s,log\n\
         rv,musl:plain_testcode.sh,finished,0,1.0,\n",
    )
    .unwrap();
    let legacy = harness.run(
        &[
            "--json",
            "resume",
            legacy_csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_eq!(legacy.status.code(), Some(1));
    let document = json_document(&legacy);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("resume"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("manifest") || text.contains("history"))
            })),
        "{data}"
    );
    assert!(
        data["evidence"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_dir()),
        "{data}"
    );
    assert_eq!(data["requests"], json!([]));
    assert_eq!(data["shards"], json!([]));
    assert_eq!(
        data["source_results_csv"],
        json!(legacy_csv.canonicalize().unwrap().display().to_string())
    );
    assert!(
        String::from_utf8_lossy(&legacy.stderr).contains("manifest")
            || String::from_utf8_lossy(&legacy.stderr).contains("history"),
        "{}",
        String::from_utf8_lossy(&legacy.stderr)
    );
    assert!(harness.qemu_launches().is_empty());
}

#[test]
fn scan_and_resume_require_snapshot() {
    let harness = Harness::new();
    let results = harness.results.to_str().unwrap();

    // Normal scan launches with -snapshot.
    let scan = harness.run(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_success(&scan, "normal scan");
    let launches = harness.qemu_launches();
    assert!(!launches.is_empty(), "normal scan did not launch a VM");
    assert!(
        launches.iter().all(|line| line.contains("-snapshot")),
        "scan launch omitted -snapshot: {launches:?}"
    );
    let evidence = harness
        .evidence_dirs()
        .into_iter()
        .find(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("shards-")
        })
        .expect("scan evidence directory");
    let csv = evidence.join("results.csv");

    // Make one planned script unfinished so resume must launch it.
    let text = fs::read_to_string(&csv).unwrap();
    let mut changed = false;
    let updated: Vec<String> = text
        .lines()
        .map(|line| {
            if line.starts_with("rv,musl:plain_testcode.sh,") {
                changed = true;
                let mut fields: Vec<&str> = line.split(',').collect();
                fields[2] = "not_run_resource_guard";
                fields[3] = "";
                fields[4] = "0";
                fields.join(",")
            } else {
                line.to_owned()
            }
        })
        .collect();
    assert!(changed);
    fs::write(&csv, updated.join("\n") + "\n").unwrap();

    // Dangerous configuration is rejected before any container or VM starts.
    let qemu_before = harness.qemu_launches().len();
    let containers_before = harness.container_calls();
    let bad_scan = harness.run(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        Some("n"),
    );
    assert_failure(&bad_scan, "scan with SNAPSHOT=n");
    let stderr = String::from_utf8_lossy(&bad_scan.stderr);
    assert!(stderr.contains("SNAPSHOT=y"), "{stderr}");
    assert_eq!(harness.qemu_launches().len(), qemu_before);
    assert_eq!(harness.container_calls(), containers_before);

    let bad_resume = harness.run(
        &[
            "resume",
            csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        Some("n"),
    );
    assert_failure(&bad_resume, "resume with SNAPSHOT=n");
    let stderr = String::from_utf8_lossy(&bad_resume.stderr);
    assert!(stderr.contains("SNAPSHOT=y"), "{stderr}");
    assert_eq!(harness.qemu_launches().len(), qemu_before);
    assert_eq!(harness.container_calls(), containers_before);

    // Normal resume launches the unfinished request with -snapshot.
    let resume = harness.run(
        &[
            "resume",
            csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_success(&resume, "normal resume");
    let launches = harness.qemu_launches();
    assert_eq!(launches.len(), qemu_before + 1);
    assert!(
        launches
            .last()
            .is_some_and(|line| line.contains("-snapshot")),
        "resume launch omitted -snapshot: {launches:?}"
    );
    let qemu_after_resume = launches.len();

    // Legacy CSV without a plan remains history-only, not a safe resume input.
    let legacy_dir = harness.results.join("legacy");
    fs::create_dir(&legacy_dir).unwrap();
    let legacy_csv = legacy_dir.join("results.csv");
    fs::write(
        &legacy_csv,
        "arch,selector,status,return_code,duration_s,log\n\
         rv,musl:plain_testcode.sh,finished,0,1.0,\n",
    )
    .unwrap();
    let legacy = harness.run(
        &[
            "resume",
            legacy_csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_failure(&legacy, "legacy CSV resume");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&legacy.stdout),
        String::from_utf8_lossy(&legacy.stderr)
    );
    assert!(
        combined.contains("manifest") || combined.contains("history"),
        "expected history-only diagnostic, got: {combined}"
    );
    assert_eq!(harness.qemu_launches().len(), qemu_after_resume);
}

fn human_evidence_dir(text: &str) -> PathBuf {
    text.lines()
        .find_map(|line| line.trim().strip_prefix("证据目录：").map(PathBuf::from))
        .unwrap_or_else(|| panic!("缺少证据目录行：{text}"))
}

#[test]
fn human_scan_summary_process_output_controls_and_verbose_stay_off_stdout() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("human-scan-results");
    let results_arg = results.display().to_string();
    let args = [
        "scan",
        "rv",
        "-j",
        "1",
        "--results-dir",
        results_arg.as_str(),
        "--timeout",
        "10",
        "--ltp-timeout",
        "10",
    ];
    let default = harness.run_env(
        &args,
        None,
        &[
            ("FAKE_SHARD_PROCESS_OUTPUT", "scan-default"),
            ("FAKE_QEMU_PROCESS_OUTPUT", "scan-qemu-default"),
        ],
    );
    assert_success(&default, "default human scan");
    let out = String::from_utf8_lossy(&default.stdout);
    let err = String::from_utf8_lossy(&default.stderr);
    assert!(out.contains("扫描覆盖：结果记录 4/4 个计划分片"), "{out}");
    assert!(out.contains("完成 4 个，失败 0 个，未运行 0 个"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    assert!(out.contains("过程日志："), "{out}");
    assert!(out.contains("结果清单："), "{out}");
    assert!(out.contains("下一步："), "{out}");
    assert!(out.contains("结果：扫描完成，全部分片完成"), "{out}");
    assert!(!out.contains("architectures=rv"), "{out}");
    assert!(!out.contains("selected_shards="), "{out}");
    assert!(!out.contains("finished rc="), "{out}");
    assert!(err.contains("开始分片"), "{err}");
    for stream in [&out, &err] {
        assert!(!stream.contains("scan-default"), "{stream}");
        assert!(!stream.contains("scan-qemu-default"), "{stream}");
    }
    let evidence = human_evidence_dir(&out);
    let process_log = fs::read_to_string(evidence.join("process.log")).unwrap();
    assert!(
        process_log.contains("build-stdout:scan-default"),
        "{process_log}"
    );
    assert!(
        process_log.contains("build-stderr:scan-default"),
        "{process_log}"
    );
    let qemu_logged = fs::read_dir(&evidence)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "log"))
        .any(|path| {
            fs::read_to_string(path)
                .unwrap_or_default()
                .contains("qemu-stdout:scan-qemu-default")
        });
    assert!(qemu_logged, "qemu raw output missing from shard logs");

    let mut verbose_args = args.to_vec();
    verbose_args.push("--verbose");
    let verbose = harness.run_env(
        &verbose_args,
        None,
        &[
            ("FAKE_SHARD_PROCESS_OUTPUT", "scan-verbose"),
            ("FAKE_QEMU_PROCESS_OUTPUT", "scan-qemu-verbose"),
        ],
    );
    assert_success(&verbose, "verbose scan");
    assert!(!String::from_utf8_lossy(&verbose.stdout).contains("scan-verbose"));
    assert!(!String::from_utf8_lossy(&verbose.stdout).contains("scan-qemu-verbose"));
    let err = String::from_utf8_lossy(&verbose.stderr);
    assert!(err.contains("build-stdout:scan-verbose"), "{err}");
    assert!(err.contains("build-stderr:scan-verbose"), "{err}");
    assert!(err.contains("qemu-stdout:scan-qemu-verbose"), "{err}");
    assert!(err.contains("qemu-stderr:scan-qemu-verbose"), "{err}");

    let mut quiet_args = args.to_vec();
    quiet_args.push("--quiet");
    let quiet = harness.run_env(
        &quiet_args,
        None,
        &[
            ("FAKE_SHARD_PROCESS_OUTPUT", "scan-quiet"),
            ("FAKE_QEMU_PROCESS_OUTPUT", "scan-qemu-quiet"),
        ],
    );
    assert_success(&quiet, "quiet scan");
    let out = String::from_utf8_lossy(&quiet.stdout);
    let err = String::from_utf8_lossy(&quiet.stderr);
    assert!(out.contains("扫描覆盖：结果记录 4/4 个计划分片"), "{out}");
    assert!(out.contains("结果：扫描完成，全部分片完成"), "{out}");
    for forbidden in [
        "开始分片",
        "正在读取公开盘清单",
        "正在构建",
        "收尾检查",
        "心跳：",
        "耗时 ",
        "scan-quiet",
        "scan-qemu-quiet",
    ] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
        assert!(!out.contains(forbidden), "{forbidden} in {out}");
    }

    let mut quiet_verbose_args = args.to_vec();
    quiet_verbose_args.extend(["--quiet", "--verbose"]);
    let quiet_verbose = harness.run_env(
        &quiet_verbose_args,
        None,
        &[
            ("FAKE_SHARD_PROCESS_OUTPUT", "scan-qv"),
            ("FAKE_QEMU_PROCESS_OUTPUT", "scan-qemu-qv"),
        ],
    );
    assert_success(&quiet_verbose, "quiet verbose scan");
    assert!(String::from_utf8_lossy(&quiet_verbose.stdout).contains("结果：扫描完成"));
    let err = String::from_utf8_lossy(&quiet_verbose.stderr);
    assert!(err.contains("build-stdout:scan-qv"), "{err}");
    assert!(err.contains("qemu-stdout:scan-qemu-qv"), "{err}");
    for forbidden in ["开始分片", "心跳：", "耗时 "] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
    }

    let json_results = harness._tmp.path().join("json-verbose-scan-results");
    let json_verbose = harness.run_env(
        &[
            "--json",
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            json_results.to_str().unwrap(),
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
            "--verbose",
        ],
        None,
        &[("FAKE_QEMU_PROCESS_OUTPUT", "scan-json-verbose")],
    );
    assert_eq!(
        json_verbose.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&json_verbose.stdout),
        String::from_utf8_lossy(&json_verbose.stderr)
    );
    json_document(&json_verbose);
    assert!(!String::from_utf8_lossy(&json_verbose.stdout).contains("scan-json-verbose"));
    let err = String::from_utf8_lossy(&json_verbose.stderr);
    assert!(err.contains("qemu-stdout:scan-json-verbose"), "{err}");
    assert!(err.contains("证据目录："), "{err}");
}

#[test]
fn human_scan_failures_and_resume_rejections_explain_result_and_next_step() {
    let harness = Harness::new();
    let mut runs = 0;
    let mut next_results = || {
        runs += 1;
        harness
            ._tmp
            .path()
            .join(format!("human-failure-results-{runs}"))
            .display()
            .to_string()
    };

    let results = next_results();
    let failed = harness.run_env(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            &results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
        &[("FAKE_QEMU_EXIT", "3")],
    );
    assert_eq!(failed.status.code(), Some(1));
    let out = String::from_utf8_lossy(&failed.stdout);
    assert!(out.contains("失败分片："), "{out}");
    assert!(out.contains("状态 finished，返回码 3"), "{out}");
    assert!(out.contains("失败 4 个"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    assert!(out.contains("下一步："), "{out}");
    assert!(out.contains("结果：存在失败分片"), "{out}");
    let err = String::from_utf8_lossy(&failed.stderr);
    assert!(err.contains("scan 未完成（退出码 1）"), "{err}");

    let results = next_results();
    let build = harness.run_env(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            &results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
        &[("FAKE_BUILD_EXIT", "7")],
    );
    assert_eq!(build.status.code(), Some(7));
    let out = String::from_utf8_lossy(&build.stdout);
    assert!(out.contains("内核构建失败"), "{out}");
    assert!(
        out.contains("错误：shard build failed (exit code 7)"),
        "{out}"
    );
    assert!(out.contains("过程日志："), "{out}");
    assert!(out.contains("下一步："), "{out}");
    let err = String::from_utf8_lossy(&build.stderr);
    assert!(err.contains("scan 未完成（退出码 7）"), "{err}");

    let results = next_results();
    let finish = harness.run_env(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            &results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
        &[("FAKE_FINISH_EXIT", "5")],
    );
    assert_eq!(finish.status.code(), Some(2));
    let out = String::from_utf8_lossy(&finish.stdout);
    assert!(out.contains("收尾（finish）失败"), "{out}");
    assert!(out.contains("shard finish failed (exit code 5)"), "{out}");
    assert!(out.contains("下一步："), "{out}");

    let results = next_results();
    let quiet_fail = harness.run_env(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            &results,
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
            "--quiet",
        ],
        None,
        &[("FAKE_QEMU_EXIT", "3")],
    );
    assert_eq!(quiet_fail.status.code(), Some(1));
    let out = String::from_utf8_lossy(&quiet_fail.stdout);
    assert!(out.contains("失败分片："), "{out}");
    assert!(out.contains("结果：存在失败分片"), "{out}");
    let err = String::from_utf8_lossy(&quiet_fail.stderr);
    assert!(err.contains("scan 未完成（退出码 1）"), "{err}");
    for forbidden in ["开始分片", "心跳：", "耗时 "] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
    }

    // Recovery rejection keeps the nonzero exit and explains the next step.
    let legacy_dir = harness.results.join("human-legacy-reject");
    fs::create_dir(&legacy_dir).unwrap();
    let legacy_csv = legacy_dir.join("results.csv");
    fs::write(
        &legacy_csv,
        "arch,selector,status,return_code,duration_s,log\n\
         rv,musl:plain_testcode.sh,finished,0,1.0,\n",
    )
    .unwrap();
    let rejected = harness.run(
        &[
            "resume",
            legacy_csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            harness.results.to_str().unwrap(),
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_failure(&rejected, "human legacy resume rejection");
    let out = String::from_utf8_lossy(&rejected.stdout);
    assert!(out.contains("恢复被拒绝"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    assert!(out.contains("下一步："), "{out}");
    let err = String::from_utf8_lossy(&rejected.stderr);
    assert!(err.contains("manifest") || err.contains("history"), "{err}");

    // Completed resume reports that there is no unfinished task and exits 0.
    let complete_results = harness._tmp.path().join("human-complete-scan");
    let scan = harness.run(
        &[
            "scan",
            "rv",
            "-j",
            "1",
            "--results-dir",
            complete_results.to_str().unwrap(),
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_success(&scan, "complete scan for resume");
    let evidence = human_evidence_dir(&String::from_utf8_lossy(&scan.stdout));
    let csv = evidence.join("results.csv");
    let skipped = harness.run(
        &[
            "resume",
            csv.to_str().unwrap(),
            "--arch",
            "rv",
            "-j",
            "1",
            "--results-dir",
            complete_results.to_str().unwrap(),
            "--timeout",
            "10",
            "--ltp-timeout",
            "10",
        ],
        None,
    );
    assert_success(&skipped, "completed resume");
    let out = String::from_utf8_lossy(&skipped.stdout);
    assert!(out.contains("没有未完成任务，无需恢复。"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    assert!(out.contains("下一步："), "{out}");
    assert!(
        out.contains("结果：恢复完成，没有未完成任务（退出码 0）"),
        "{out}"
    );
    let err = String::from_utf8_lossy(&skipped.stderr);
    assert!(!err.contains("开始分片"), "{err}");
}

#[test]
fn scan_dispatch_heartbeat_appears_and_quiet_suppresses_it() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("scan-hb-results");
    let args = [
        "scan",
        "rv",
        "-j",
        "1",
        "--results-dir",
        results.to_str().unwrap(),
        "--timeout",
        "10",
        "--ltp-timeout",
        "10",
        "ltp-batch:musl:open10",
    ];
    let output = harness.run_env(
        &args,
        None,
        &[
            ("FAKE_QEMU_SLEEP", "0.25"),
            ("XTEST_HEARTBEAT_INTERVAL_SECS", "0.05"),
        ],
    );
    assert_success(&output, "scan heartbeat");
    let out = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("心跳：已耗时"), "{err}");
    assert!(err.contains("当前阶段：scan 分片调度"), "{err}");
    assert!(!out.contains("心跳："), "{out}");
    assert!(out.contains("扫描覆盖：结果记录 1/1 个计划分片"), "{out}");

    let quiet_results = harness._tmp.path().join("scan-hb-quiet-results");
    let quiet_results_arg = quiet_results.display().to_string();
    let quiet_args = [
        "scan",
        "rv",
        "-j",
        "1",
        "--results-dir",
        quiet_results_arg.as_str(),
        "--timeout",
        "10",
        "--ltp-timeout",
        "10",
        "ltp-batch:musl:open10",
        "--quiet",
    ];
    let output = harness.run_env(
        &quiet_args,
        None,
        &[
            ("FAKE_QEMU_SLEEP", "0.25"),
            ("XTEST_HEARTBEAT_INTERVAL_SECS", "0.05"),
        ],
    );
    assert_success(&output, "quiet scan heartbeat");
    let out = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(out.contains("扫描覆盖：结果记录 1/1 个计划分片"), "{out}");
    for forbidden in ["心跳：", "开始分片", "耗时 "] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
    }
}
