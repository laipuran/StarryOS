use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use tempfile::TempDir;

struct Harness {
    _tmp: TempDir,
    root: PathBuf,
    results: PathBuf,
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
import json, os, sys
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
    print(json.dumps({arch: listing() for arch in args[1:]}), flush=True)
elif args[0] == "--build":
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
exit 0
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
            _tmp: tmp,
            root,
            results,
            bin,
            kernels,
        }
    }

    fn run(&self, args: &[&str], snapshot: Option<&str>) -> Output {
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
            .env("TEST_MIN_MEM_GIB", "0.001")
            .env_remove("SNAPSHOT")
            .env_remove("TEST_RESUME_FROM");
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
        !String::from_utf8_lossy(&missing.stdout).contains("No unfinished shards"),
        "missing rows were treated as complete: {}",
        String::from_utf8_lossy(&missing.stdout)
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
