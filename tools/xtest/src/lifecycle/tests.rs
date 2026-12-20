use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::json;

use crate::{
    campaign::Campaign,
    presentation,
    resources::{PortRequest, VmRequest, host_pool_at},
};
use tempfile::{TempDir, tempdir};

use super::*;
use super::{
    execution::{ExecutionModeOptions, execute_in_mode},
    runtime::PROCESS_LOG,
    source::{
        DiskDigestCache, RunContext, git_path, prepare_invocation, save_source, sha256_hex,
        snapshot,
    },
    timing::Timings,
};

const FAKE_CONTAINER: &str = r#"#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --print-image ]]; then
    echo "starryos-dev:test"
    exit 0
fi
exec "$@"
"#;

const FAKE_FULL_RUN: &str = r##"import hashlib, json, os, signal, sys, time
from pathlib import Path

if len(sys.argv) == 3 and sys.argv[1] == "--plan":
    arch = sys.argv[2]
    if arch not in ("rv", "la"):
        raise SystemExit(2)
    if log := os.environ.get("FAKE_PLAN_LOG"):
        with open(log, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({
                "LTP_PROFILE": os.environ.get("LTP_PROFILE"),
                "argv": sys.argv,
            }) + "\n")
    if signal_name := os.environ.get("FAKE_PLAN_SIGNAL"):
        os.kill(os.getppid(), getattr(signal, signal_name))
    if fail := os.environ.get("FAKE_PLAN_FAIL"):
        print(fail, file=sys.stderr, flush=True)
        raise SystemExit(3)
    if invalid := os.environ.get("FAKE_PLAN_INVALID"):
        print(invalid, flush=True)
        raise SystemExit(0)
    raw = (
        os.environ.get(f"FAKE_PLAN_JSON_{arch.upper()}")
        or os.environ.get("FAKE_PLAN_JSON")
        or '{"musl": ["m1", "m2"], "glibc": ["g1", "g2"]}'
    )
    plan = json.loads(raw)
    for extra_name, prefix in (("scripts/fixture.txt", "case:"), ("scripts/input-cases.txt", "")):
        extra = Path(extra_name)
        if extra.is_file():
            for line in extra.read_text().splitlines():
                if line.startswith(prefix) and (name := line[len(prefix):]):
                    for names in plan.values():
                        names.append(name)
    if os.environ.get("FAKE_MUTATE_IMAGE"):
        with open(Path("testdata", f"sdcard-{arch}.img"), "ab") as stream:
            stream.write(b"changed")
    if os.environ.get("FAKE_REWRITE_IMAGE"):
        image = Path("testdata", f"sdcard-{arch}.img")
        data = bytearray(image.read_bytes())
        if data:
            data[0] ^= 0xFF
        else:
            data.append(1)
        stat = image.stat()
        image.write_bytes(bytes(data))
        os.utime(image, ns=(stat.st_atime_ns, stat.st_mtime_ns))
    if os.environ.get("FAKE_REPLACE_IMAGE"):
        image = Path("testdata", f"sdcard-{arch}.img")
        data = image.read_bytes()
        stat = image.stat()
        replacement = image.with_name(image.name + ".replacement")
        replacement.write_bytes(data)
        os.utime(replacement, ns=(stat.st_atime_ns, stat.st_mtime_ns))
        os.replace(replacement, image)
    print(json.dumps(plan), flush=True)
    raise SystemExit(0)

if len(sys.argv) == 5 and sys.argv[1] == "--run":
    arch, revision, container = sys.argv[2:]
    out = Path(os.environ.get("CONTAINER_TEST_RESULTS_DIR") or "/test-results")
    inputs = json.loads((out / "inputs.json").read_text())
    calls = os.environ.get("FAKE_CALL_LOG")
    if calls:
        with open(calls, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({
                "arch": arch,
                "run_id": inputs["run_id"],
                "cases": inputs.get("replay", {}).get("cases", []),
                "ltp_profile": os.environ.get("LTP_PROFILE"),
            }) + "\n")
    if noise := os.environ.get("FAKE_PROCESS_OUTPUT"):
        print(f"launcher-stdout:{noise}", flush=True)
        print(f"launcher-stderr:{noise}", file=sys.stderr, flush=True)
    if os.environ.get("FAKE_LAUNCH_FAIL"):
        print("fake launch failure", file=sys.stderr)
        raise SystemExit(int(os.environ["FAKE_LAUNCH_FAIL"]))
    replay = inputs.get("replay")
    libcs = {replay["libc"]: replay["cases"]} if replay else inputs["planned_expected"]
    replay_data = b"fake replay image"
    if replay is not None:
        (out / "replay.img").write_bytes(replay_data)
    manifest = {
        "run_id": inputs["run_id"],
        "revision": revision,
        "source_tree": inputs["source_tree"],
        "arch": arch,
        "mode": "runner" if replay else "full",
        "expected": inputs["planned_expected"],
        "image_sha256": inputs["image_sha256"],
        "container_id": inputs["container_id"],
        "resources": inputs["resources"],
        "campaign_attempt": inputs.get("campaign_attempt"),
        "replay": replay,
        "extra_disk_sha256": (
            hashlib.sha256(replay_data).hexdigest() if replay is not None else None
        ),
        "runner_sha256": "b" * 64,
        "runner_source_sha256": (
            "8ce238a3585e5b4bc5a5d31b219ae69a510b571f66914707fca57bfda7cf00b3"
        ),
        "profile": "contest" if os.environ.get("LTP_PROFILE") == "contest" else "full",
        "contest_manifest_sha256": None,
        "timing_exclusive": bool(inputs.get("timing_exclusive")),
        "environment": {
            "SNAPSHOT": "y",
            "LTP_PROFILE": os.environ.get("LTP_PROFILE"),
        },
        "source_verified": True,
        "source_conflict": False,
        "container": container,
    }
    if os.environ.get("FAKE_CORRUPT_MANIFEST"):
        (out / "manifest.json").write_text("{not json")
    else:
        (out / "manifest.json").write_text(json.dumps(manifest, indent=2))
    limit = int(os.environ.get("FAKE_CANCEL_AFTER", "0")) or int(
        os.environ.get("FAKE_STOP_AFTER", "0")
    )
    if os.environ.get("FAKE_CANCEL_AFTER"):
        def stop(signum, frame):
            cleanup = os.environ.get("FAKE_CLEANUP")
            if cleanup:
                Path(cleanup).write_text("cleaned")
            raise SystemExit(128 + signum)
        signal.signal(signal.SIGTERM, stop)
        signal.signal(signal.SIGINT, stop)
    fail_cases = {n for n in os.environ.get("FAKE_TFAIL_CASES", "").split(",") if n}
    skip_cases = {n for n in os.environ.get("FAKE_TCONF_CASES", "").split(",") if n}
    timeout_cases = {n for n in os.environ.get("FAKE_TIMEOUT_CASES", "").split(",") if n}
    lines = []
    stats = {}
    started = 0
    for libc in ("musl", "glibc"):
        if libc not in libcs:
            continue
        names = libcs[libc]
        lines.append(f'#### OS COMP TEST GROUP START ltp-{libc} ####')
        count = 0
        nonzero = 0
        timeouts = 0
        for name in names:
            if limit and started >= limit:
                break
            lines.append(f"RUN LTP CASE {name}")
            status = 0
            if name in fail_cases:
                lines.append(
                    f"\x1b[1;31m{name}.c:42: TFAIL: {name} failed\x1b[0m\r"
                )
                status = 33
            elif name in skip_cases:
                lines.append(f"{name}.c:1: TCONF: skipped by configuration\r")
                status = 32
            else:
                lines.append(f"{name}.c:1: TPASS: ok")
            if name in timeout_cases:
                lines.append(
                    f"TIMEOUT LTP CASE {name}: deadline observed; exit may have raced"
                )
                timeouts += 1
            lines.append(f"FAIL LTP CASE {name} : {status}")
            started += 1
            count += 1
            nonzero += int(status != 0)
        lines.append(f'#### OS COMP TEST GROUP END ltp-{libc} ####')
        stats[libc] = {
            "expected": len(names),
            "started": count,
            "statuses": count,
            "nonzero": nonzero,
            "timeouts": timeouts,
        }
    for libc, names in libcs.items():
        stats.setdefault(libc, {
            "expected": len(names),
            "started": 0,
            "statuses": 0,
            "nonzero": 0,
            "timeouts": 0,
        })
    if replay is None:
        lines.append('#### OS COMP TEST GROUP START unixbench-musl ####')
        lines.append('#### OS COMP TEST GROUP END unixbench-musl ####')
    (out / f"{arch}.log").write_text("\n".join(lines) + "\n")
    if os.environ.get("FAKE_CANCEL_AFTER"):
        ready = os.environ.get("FAKE_READY")
        if ready:
            Path(ready).write_text("ready")
        while True:
            time.sleep(0.1)
    complete = started == sum(len(names) for names in libcs.values())
    summary = {
        "mode": manifest["mode"],
        "complete": complete,
        "ltp": stats,
        "errors": [],
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2))
    raise SystemExit(0 if complete else 1)

raise SystemExit(2)
"##;

struct Fixture {
    tmp: TempDir,
    repo: PathBuf,
    calls: PathBuf,
    resources: PathBuf,
    path: String,
}

impl Fixture {
    fn new() -> Self {
        let tmp = tempdir().unwrap();
        let repo = tmp.path().join("repo");
        let bin = tmp.path().join("bin");
        let calls = tmp.path().join("calls.jsonl");
        fs::create_dir_all(repo.join("scripts")).unwrap();
        fs::create_dir_all(repo.join("testdata")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        write_exec(repo.join("scripts/container.sh"), FAKE_CONTAINER);
        fs::write(repo.join("scripts/full_run.py"), FAKE_FULL_RUN).unwrap();
        fs::write(repo.join("scripts/fixture.txt"), "# placeholder\n").unwrap();
        fs::write(repo.join("probe.c"), "int main(void) { return 0; }\n").unwrap();
        fs::write(
            repo.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"test\"\n",
        )
        .unwrap();
        fs::write(repo.join(".gitignore"), "*.img\n").unwrap();
        fs::write(repo.join("testdata/sdcard-rv.img"), b"fake rv image").unwrap();
        fs::write(repo.join("testdata/sdcard-la.img"), b"fake la image").unwrap();
        write_exec(
            bin.join("docker"),
            &format!("#!/usr/bin/env bash\necho 'sha256:{}'\n", "a".repeat(64)),
        );
        git_ok(&repo, &["init", "-q"]);
        git_ok(&repo, &["config", "user.email", "xtest@example.invalid"]);
        git_ok(&repo, &["config", "user.name", "xtest"]);
        git_ok(&repo, &["add", "."]);
        git_ok(&repo, &["commit", "-q", "-m", "fixture"]);
        let path = format!("{}:{}", bin.display(), env::var("PATH").unwrap_or_default());
        let resources = tmp.path().join("xtest-resources");
        Self {
            tmp,
            repo,
            calls,
            resources,
            path,
        }
    }

    fn spec(&self, mode: &str, arch: &str, libc: Option<&str>, cases: &[&str]) -> RunSpec {
        RunSpec {
            mode: mode.into(),
            invocations: vec![InvocationSpec {
                arch: arch.into(),
                libc: libc.map(str::to_owned),
                cases: cases.iter().map(|name| (*name).into()).collect(),
            }],
            inputs: vec![],
            patches: vec![],
            timeout: None,
            profile: None,
            timing_exclusive: false,
            verbose: false,
        }
    }

    fn command(&self, spec: &RunSpec, stage: &Path, recover: Option<&Path>) -> Command {
        let plan = if spec.mode == "runner" {
            let mut plan = json!({"musl": ["m1", "m2"], "glibc": ["g1", "g2"]});
            for invocation in &spec.invocations {
                if let Some(libc) = &invocation.libc
                    && let Some(names) = plan[libc].as_array_mut()
                {
                    for case in &invocation.cases {
                        if !names
                            .iter()
                            .any(|name| name.as_str() == Some(case.as_str()))
                        {
                            names.push(json!(case));
                        }
                    }
                }
            }
            Some(serde_json::to_string(&plan).unwrap())
        } else {
            None
        };
        let mut command = Command::new(env::current_exe().unwrap());
        command
            .args(["--exact", "lifecycle::tests::helper_run", "--nocapture"])
            .current_dir(&self.repo)
            .env("LIFECYCLE_HELPER", "1")
            .env("HELPER_ROOT", &self.repo)
            .env("HELPER_STAGE", stage)
            .env("HELPER_SPEC", serde_json::to_string(spec).unwrap())
            .env("XTEST_PARENT_RUN_ID", "task-1")
            .env("XTEST_RESOURCE_DIR", &self.resources)
            .env("PATH", &self.path)
            .env("FAKE_CALL_LOG", &self.calls)
            .env("FULL_TIMEOUT", "30")
            .env("MEM", "1G")
            .env("SMP", "1")
            .env_remove("HOSTFWD_PORT")
            .env_remove("TEST_RESUME_FROM")
            .env_remove("FAKE_STOP_AFTER")
            .env_remove("FAKE_CANCEL_AFTER")
            .env_remove("FAKE_LAUNCH_FAIL")
            .env_remove("FAKE_TFAIL_CASES")
            .env_remove("FAKE_TCONF_CASES")
            .env_remove("FAKE_TIMEOUT_CASES")
            .env_remove("FAKE_CORRUPT_MANIFEST")
            .env_remove("FAKE_PROCESS_OUTPUT")
            .env_remove("FAKE_READY")
            .env_remove("FAKE_CLEANUP")
            .env_remove("FAKE_PLAN_JSON")
            .env_remove("FAKE_PLAN_JSON_RV")
            .env_remove("FAKE_PLAN_JSON_LA")
            .env_remove("FAKE_PLAN_LOG")
            .env_remove("FAKE_PLAN_SIGNAL")
            .env_remove("FAKE_PLAN_FAIL")
            .env_remove("FAKE_PLAN_INVALID")
            .env_remove("FAKE_MUTATE_IMAGE")
            .env_remove("FAKE_REWRITE_IMAGE")
            .env_remove("FAKE_REPLACE_IMAGE")
            .env_remove("XTEST_TIMING")
            .env_remove("LTP_PROFILE")
            .env_remove("HELPER_QUIET")
            .env_remove("HELPER_INTERNAL_QUIET")
            .env_remove("XTEST_HEARTBEAT_INTERVAL_SECS")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(plan) = plan {
            command.env("FAKE_PLAN_JSON", plan);
        }
        if let Some(recover) = recover {
            command.env("HELPER_RECOVER", recover);
        } else {
            command.env_remove("HELPER_RECOVER");
        }
        command
    }

    fn run(&self, spec: &RunSpec, stage: &Path, recover: Option<&Path>) -> Output {
        self.command(spec, stage, recover).output().unwrap()
    }

    fn calls(&self) -> Vec<Value> {
        fs::read_to_string(&self.calls)
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

fn write_exec(path: PathBuf, content: &str) {
    fs::write(&path, content).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn git_ok(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(root)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

#[test]
fn helper_prepare_scan() {
    let Ok(enabled) = env::var("LIFECYCLE_SCAN_HELPER") else {
        return;
    };
    assert_eq!(enabled, "1");
    let root = PathBuf::from(env::var("HELPER_ROOT").unwrap());
    let out = PathBuf::from(env::var("HELPER_OUT").unwrap());
    if let Err(error) = prepare_scan(&root, &out, &[]) {
        eprintln!("scan helper error: {error:#}");
        std::process::exit(98);
    }
}

#[test]
fn snapshot_records_local_exclude_without_entering_source_tree_or_patch() {
    let fixture = Fixture::new();
    let exclude = git_path(&fixture.repo, "info/exclude").unwrap();
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, b"local-ignored.txt\n").unwrap();
    fs::write(fixture.repo.join("local-ignored.txt"), b"ignored\n").unwrap();
    let out = fixture.tmp.path().join("snapshot-exclude");
    fs::create_dir(&out).unwrap();
    let (tree, patch) = snapshot(&fixture.repo, "HEAD", &[], &out).unwrap();
    assert_eq!(
        fs::read(out.join("git-exclude")).unwrap(),
        fs::read(&exclude).unwrap()
    );
    let source = save_source(&fixture.repo, &out, &tree, &patch).unwrap();
    assert_eq!(source["source_tree"].as_str(), Some(tree.as_str()));
    let tree_text = String::from_utf8(fs::read(out.join("source.ls-tree")).unwrap()).unwrap();
    assert!(!tree_text.contains("local-ignored.txt"));
    let patch_text = String::from_utf8_lossy(&patch);
    assert!(!patch_text.contains("local-ignored.txt"));
}

#[test]
fn prepare_scan_records_local_exclude_for_linked_worktree() {
    let fixture = Fixture::new();
    let linked = fixture.tmp.path().join("linked");
    git_ok(
        &fixture.repo,
        &[
            "worktree",
            "add",
            "--detach",
            linked.to_str().unwrap(),
            "HEAD",
        ],
    );
    let exclude = fixture.repo.join(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, b"scripts/__pycache__/\n").unwrap();
    fs::create_dir_all(linked.join("scripts/__pycache__")).unwrap();
    fs::write(linked.join("scripts/__pycache__/cache.pyc"), b"cache").unwrap();
    let out = fixture.tmp.path().join("scan-out");
    fs::create_dir(&out).unwrap();
    let output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "lifecycle::tests::helper_prepare_scan",
            "--nocapture",
        ])
        .current_dir(&linked)
        .env("LIFECYCLE_SCAN_HELPER", "1")
        .env("HELPER_ROOT", &linked)
        .env("HELPER_OUT", &out)
        .env("XTEST_PARENT_RUN_ID", "task-scan")
        .env("PATH", &fixture.path)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read(out.join("git-exclude")).unwrap(),
        fs::read(&exclude).unwrap()
    );
    let tree_text = String::from_utf8(fs::read(out.join("source.ls-tree")).unwrap()).unwrap();
    assert!(!tree_text.contains("__pycache__"));
    let patch_text = fs::read_to_string(out.join("combined.patch")).unwrap();
    assert!(!patch_text.contains("__pycache__"));
    let inputs: Value =
        serde_json::from_slice(&fs::read(out.join("inputs.json")).unwrap()).unwrap();
    assert_eq!(inputs["source_checks"]["prepared"], "verified");
}

#[test]
fn helper_run() {
    let Ok(enabled) = env::var("LIFECYCLE_HELPER") else {
        return;
    };
    assert_eq!(enabled, "1");
    let spec: RunSpec = serde_json::from_str(&env::var("HELPER_SPEC").unwrap()).unwrap();
    let root = PathBuf::from(env::var("HELPER_ROOT").unwrap());
    let stage = PathBuf::from(env::var("HELPER_STAGE").unwrap());
    let recover = env::var_os("HELPER_RECOVER").map(PathBuf::from);
    let result = if env::var("HELPER_INTERNAL_QUIET").as_deref() == Ok("1") {
        execute_in_quiet(
            &root,
            &spec,
            recover.as_deref(),
            env::var("XTEST_PARENT_RUN_ID").ok(),
            stage,
        )
    } else {
        let quiet = env::var("HELPER_QUIET").as_deref() == Ok("1");
        execute_in_mode(
            &root,
            &spec,
            recover.as_deref(),
            env::var("XTEST_PARENT_RUN_ID").ok(),
            ExecutionModeOptions {
                stage,
                progress: true,
                quiet,
                json: false,
                import: ImportOptions::default(),
            },
        )
        .map(|result| result.exit.code as i32)
    };
    match result {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("helper error: {error:#}");
            std::process::exit(98);
        }
    }
}

#[test]
fn patched_run_isolates_worktree_and_records_snapshot() {
    let fixture = Fixture::new();
    let patch = fixture.tmp.path().join("candidate.patch");
    let bytes = b"--- a/scripts/fixture.txt\n+++ b/scripts/fixture.txt\n@@ -1 +1 @@\n-# placeholder\n+# patched\n";
    fs::write(&patch, bytes).unwrap();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    spec.patches.push(patch);
    let stage = fixture.tmp.path().join("campaign-patch");
    let output = fixture.run(&spec, &stage, None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let worktree = fixture.tmp.path().join("starryos-campaign-patch-0");
    assert_eq!(
        fs::read_to_string(worktree.join("scripts/fixture.txt")).unwrap(),
        "# patched\n"
    );
    assert!(worktree.join("testdata/sdcard-rv.img").is_file());
    let coverage = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
    assert!(coverage.conflicts.is_empty(), "{:?}", coverage.conflicts);
    let run = stage.join(&coverage.assignments[0].run_id);
    let inputs: Value =
        serde_json::from_slice(&fs::read(run.join("inputs.json")).unwrap()).unwrap();
    assert_eq!(inputs["worktree"], worktree.display().to_string());
    assert_eq!(inputs["patches"][0]["file"], "candidate-0.patch");
    assert_eq!(inputs["patches"][0]["sha256"], sha256_hex(bytes));
    assert_eq!(
        fs::read(run.join("candidate-0.patch")).unwrap(),
        bytes.to_vec()
    );
    assert!(
        String::from_utf8_lossy(&fs::read(run.join("combined.patch")).unwrap())
            .contains("+# patched")
    );
    assert_eq!(fixture.calls().len(), 1);
}

#[test]
fn real_preparation_failure_leaves_no_campaign_or_launch() {
    let fixture = Fixture::new();
    let patch = fixture.tmp.path().join("bad.patch");
    fs::write(
        &patch,
        b"--- a/missing\n+++ b/missing\n@@ -1 +1 @@\n-a\n+b\n",
    )
    .unwrap();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    spec.patches.push(patch);
    let stage = fixture.tmp.path().join("campaign-stage");
    let output = fixture.run(&spec, &stage, None);
    assert_eq!(output.status.code(), Some(98));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("helper error"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!stage.exists());
    let worktree = fixture.tmp.path().join("starryos-campaign-stage-0");
    assert!(!worktree.exists());
    let list = Command::new("git")
        .current_dir(&fixture.repo)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .unwrap();
    assert!(
        !String::from_utf8_lossy(&list.stdout).contains("starryos-campaign-stage-0"),
        "{}",
        String::from_utf8_lossy(&list.stdout)
    );
    assert!(fixture.calls().is_empty());
}

#[test]
fn patched_preflight_failure_removes_worktrees_and_stage() {
    let fixture = Fixture::new();
    let patch = fixture.tmp.path().join("preflight-fail.patch");
    fs::write(
            &patch,
            b"--- a/scripts/fixture.txt\n+++ b/scripts/fixture.txt\n@@ -1 +1 @@\n-# placeholder\n+# patched\n",
        )
        .unwrap();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["missing-case"]);
    spec.patches.push(patch);
    spec.invocations.push(InvocationSpec {
        arch: "rv".into(),
        libc: Some("glibc".into()),
        cases: vec!["missing-case".into()],
    });
    let stage = fixture.tmp.path().join("campaign-preflight-patch-failure");
    let output = fixture
        .command(&spec, &stage, None)
        .env(
            "FAKE_PLAN_JSON",
            r#"{"musl": ["present"], "glibc": ["present"]}"#,
        )
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(98),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!stage.exists(), "preflight failure left campaign stage");
    for index in 0..2 {
        let worktree = fixture
            .tmp
            .path()
            .join(format!("starryos-campaign-preflight-patch-failure-{index}"));
        assert!(!worktree.exists(), "left worktree {}", worktree.display());
    }
    let list = Command::new("git")
        .current_dir(&fixture.repo)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&list.stdout);
    assert!(!listed.contains("starryos-campaign-preflight-patch-failure"));
    assert!(fixture.calls().is_empty());
}

#[test]
fn preparation_interrupt_cleans_worktrees_and_returns_cancelled_exit_one() {
    let fixture = Fixture::new();
    let patch = fixture.tmp.path().join("interrupt.patch");
    fs::write(
            &patch,
            b"--- a/scripts/fixture.txt\n+++ b/scripts/fixture.txt\n@@ -1 +1 @@\n-# placeholder\n+# interrupted\n",
        )
        .unwrap();
    let mut spec = fixture.spec("full", "rv", None, &[]);
    spec.patches.push(patch);
    spec.invocations.push(InvocationSpec {
        arch: "la".into(),
        libc: None,
        cases: Vec::new(),
    });
    let stage = fixture.tmp.path().join("campaign-prep-interrupt");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PLAN_SIGNAL", "SIGTERM")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("信号 15"), "{stderr}");
    assert!(!stage.exists());
    let worktree = fixture
        .tmp
        .path()
        .join("starryos-campaign-prep-interrupt-0");
    assert!(!worktree.exists());
    let list = Command::new("git")
        .current_dir(&fixture.repo)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&list.stdout).contains("starryos-campaign-prep-interrupt"));
    assert!(fixture.calls().is_empty());
}

#[test]
fn runner_preflight_lists_all_missing_before_launch() {
    let fixture = Fixture::new();
    let mut spec = fixture.spec(
        "runner",
        "rv",
        Some("musl"),
        &["present", "missing1", "missing2", "missing1"],
    );
    spec.invocations.push(InvocationSpec {
        arch: "rv".into(),
        libc: Some("glibc".into()),
        cases: vec!["present".into(), "missing-glibc".into()],
    });
    spec.invocations.push(InvocationSpec {
        arch: "la".into(),
        libc: Some("glibc".into()),
        cases: vec!["present".into(), "missing-la".into()],
    });
    let stage = fixture.tmp.path().join("campaign-preflight-missing");
    let plans = fixture.tmp.path().join("plans.jsonl");
    let output = fixture
        .command(&spec, &stage, None)
        .env(
            "FAKE_PLAN_JSON_RV",
            r#"{"musl": ["present"], "glibc": ["present"]}"#,
        )
        .env(
            "FAKE_PLAN_JSON_LA",
            r#"{"musl": ["present"], "glibc": ["present"]}"#,
        )
        .env("FAKE_PLAN_LOG", &plans)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(98),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    for needle in [
        "run 预检失败",
        "缺失",
        "[rv musl] missing1",
        "[rv musl] missing2",
        "[rv glibc] missing-glibc",
        "[la glibc] missing-la",
    ] {
        assert!(stderr.contains(needle), "missing `{needle}`: {stderr}");
    }
    assert_eq!(stderr.matches("missing1").count(), 1, "{stderr}");
    for hidden in [
        "[rv musl] present",
        "[rv glibc] present",
        "[la glibc] present",
    ] {
        assert!(!stderr.contains(hidden), "unexpected `{hidden}`: {stderr}");
    }
    assert!(fixture.calls().is_empty(), "preflight must not launch QEMU");
    assert!(!stage.exists(), "preflight failure left campaign stage");
    let plan_log: Vec<Value> = fs::read_to_string(&plans)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        plan_log
            .iter()
            .map(|entry| entry["argv"].as_array().unwrap().clone())
            .collect::<Vec<_>>(),
        [
            vec![json!("scripts/full_run.py"), json!("--plan"), json!("rv")],
            vec![json!("scripts/full_run.py"), json!("--plan"), json!("la")]
        ]
    );
}

#[test]
fn runner_preflight_discovery_failure_and_invalid_plan_fail_without_launch() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    let failed_stage = fixture.tmp.path().join("campaign-preflight-fail");
    let output = fixture
        .command(&spec, &failed_stage, None)
        .env("FAKE_PLAN_FAIL", "public disk discovery crashed")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(98));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("公开盘的 LTP 用例发现命令失败"), "{stderr}");
    assert!(stderr.contains("public disk discovery crashed"), "{stderr}");
    assert!(stderr.contains("rv"), "{stderr}");
    assert!(fixture.calls().is_empty());
    assert!(!failed_stage.exists());

    for (label, env_name, value) in [
        ("syntax", "FAKE_PLAN_INVALID", "{not json"),
        ("shape", "FAKE_PLAN_JSON", r#"{"musl": "not-a-list"}"#),
    ] {
        let stage = fixture
            .tmp
            .path()
            .join(format!("campaign-preflight-{label}"));
        let output = fixture
            .command(&spec, &stage, None)
            .env(env_name, value)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(98), "{label}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("不是合法 JSON"), "{label}: {stderr}");
        assert!(stderr.contains("rv"), "{label}: {stderr}");
        assert!(fixture.calls().is_empty(), "{label}");
        assert!(!stage.exists(), "{label}");
    }
}

#[test]
fn runner_preflight_runs_in_prepared_worktree_with_patch_and_input() {
    let fixture = Fixture::new();
    let patch = fixture.tmp.path().join("preflight.patch");
    fs::write(
            &patch,
            b"--- a/scripts/fixture.txt\n+++ b/scripts/fixture.txt\n@@ -1 +1,2 @@\n # placeholder\n+case:patched-case\n",
        )
        .unwrap();
    let input = fixture.repo.join("scripts/input-cases.txt");
    fs::write(&input, "input-case\n").unwrap();
    let mut spec = fixture.spec(
        "runner",
        "rv",
        Some("musl"),
        &["patched-case", "input-case", "patched-case"],
    );
    spec.patches.push(patch);
    spec.inputs.push(PathBuf::from("scripts/input-cases.txt"));
    let stage = fixture.tmp.path().join("campaign-preflight-worktree");
    let output = fixture
        .command(&spec, &stage, None)
        .env_remove("FAKE_PLAN_JSON")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let calls = fixture.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0]["cases"],
        json!(["patched-case", "input-case", "patched-case"])
    );
}

#[test]
fn full_does_not_run_runner_preflight() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-full-no-preflight");
    let plans = fixture.tmp.path().join("full-plans.jsonl");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PLAN_LOG", &plans)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read_to_string(&plans).unwrap().lines().count(), 1);
    assert_eq!(fixture.calls().len(), 1);
}

#[test]
fn launch_failure_records_attempt_and_recovery_refuses_silent_retry() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A", "B"]);
    let stage = fixture.tmp.path().join("campaign-launch-fail");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_LAUNCH_FAIL", "3")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("执行未完成（退出码 1）"), "{stderr}");
    assert!(!stderr.contains("complete=false"), "{stderr}");
    assert_eq!(fixture.calls().len(), 1);
    let campaign = Campaign::open(&stage).unwrap();
    let coverage = campaign.rebuild(&stage).unwrap();
    assert_eq!(coverage.assignments.len(), 1);
    assert!(
        coverage
            .conflicts
            .iter()
            .any(|line| line.contains("missing launch evidence")),
        "{:?}",
        coverage.conflicts
    );
    let recover_stage = fixture.tmp.path().join("campaign-recover");
    let recover = fixture.run(&spec, &recover_stage, Some(&stage));
    assert_eq!(recover.status.code(), Some(98));
    let stderr = String::from_utf8_lossy(&recover.stderr);
    assert!(stderr.contains("unsafe recovery"), "{stderr}");
    assert!(stderr.contains("missing launch evidence"), "{stderr}");
    assert_eq!(
        fixture.calls().len(),
        1,
        "started or uncertain run must not retry"
    );
}

#[test]
fn cancellation_after_started_position_recovers_only_unstarted_suffix() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A.32", "A.32", "B.64"]);
    let stage = fixture.tmp.path().join("campaign-cancel");
    let ready = fixture.tmp.path().join("ready");
    let cleanup = fixture.tmp.path().join("cleanup");
    let mut child: Child = fixture
        .command(&spec, &stage, None)
        .env("FAKE_CANCEL_AFTER", "1")
        .env("FAKE_READY", &ready)
        .env("FAKE_CLEANUP", &cleanup)
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready.exists() && Instant::now() < deadline {
        assert!(
            child.try_wait().unwrap().is_none(),
            "helper exited before ready"
        );
        thread::sleep(Duration::from_millis(20));
    }
    assert!(ready.exists(), "fake run did not reach ready state");
    signals::send(child.id(), 15);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(cleanup.exists(), "cancellation did not reach launcher");
    assert_eq!(fixture.calls().len(), 1);

    let campaign = Campaign::open(&stage).unwrap();
    let before = campaign.rebuild(&stage).unwrap();
    assert!(before.conflicts.is_empty(), "{:?}", before.conflicts);
    assert_eq!(
        (before.assignments.len(), before.started, before.statuses),
        (1, 1, 1)
    );
    assert_eq!(before.positions[0].name, "A.32");
    assert!(before.positions[0].first.is_some());
    assert!(before.positions[1].first.is_none());
    assert!(before.positions[2].first.is_none());
    let run = crate::import::load(&stage.join(&before.assignments[0].run_id)).unwrap();
    assert_eq!(run.complete, Some(false));
    assert_eq!(run.summary["host_signal"], 15);
    assert_eq!(run.summary["host_exit"], 143);
    assert!(
        run.errors
            .iter()
            .any(|e| e == "host interrupted by signal 15")
    );
    let first_inputs: Value = serde_json::from_slice(
        &fs::read(
            stage
                .join(&campaign.rebuild(&stage).unwrap().assignments[0].run_id)
                .join("inputs.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(first_inputs["source_checks"]["prepared"], "verified");

    let recover_stage = fixture.tmp.path().join("campaign-cancel-recover");
    let original_timings = fs::read(stage.join("timings.json")).unwrap();
    let output = fixture.run(&spec, &recover_stage, Some(&stage));
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !recover_stage.exists(),
        "successful recovery left empty staging directory"
    );
    assert_eq!(
        fs::read(stage.join("timings.json")).unwrap(),
        original_timings
    );
    let recovery_timings: Vec<_> = fs::read_dir(&stage)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with("timings-") && name.ends_with(".json"))
        .collect();
    assert_eq!(recovery_timings.len(), 1, "{recovery_timings:?}");
    let calls = fixture.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["cases"], json!(["A.32", "A.32", "B.64"]));
    assert_eq!(calls[1]["cases"], json!(["A.32", "B.64"]));
    assert_ne!(calls[0]["run_id"], calls[1]["run_id"]);

    let after = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
    assert!(after.conflicts.is_empty(), "{:?}", after.conflicts);
    assert_eq!(
        (after.assignments.len(), after.started, after.statuses),
        (2, 3, 3)
    );
    assert_eq!(after.assignments[1].ordinals["musl"], [2, 3]);
    assert_eq!(
        after.assignments[1].resume_from.as_deref(),
        Some(
            campaign.rebuild(&stage).unwrap().assignments[0]
                .run_id
                .as_str()
        )
    );
    assert_eq!(
        after.positions[0].first.as_ref().unwrap().run_id,
        calls[0]["run_id"].as_str().unwrap()
    );
    assert_eq!(
        after.positions[1].first.as_ref().unwrap().run_id,
        calls[1]["run_id"].as_str().unwrap()
    );
}

#[test]
fn changed_prepared_image_stops_before_launch_or_attempt() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-image-change");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_MUTATE_IMAGE", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(98));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("prepared test image changed"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(fixture.calls().is_empty());
    let campaign = Campaign::open(&stage).unwrap();
    assert!(campaign.rebuild(&stage).unwrap().assignments.is_empty());
}

#[test]
fn preparation_reuses_same_arch_disk_baseline_but_relaunches_hash_fully() {
    let fixture = Fixture::new();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A.32"]);
    spec.invocations.push(InvocationSpec {
        arch: "rv".into(),
        libc: Some("glibc".into()),
        cases: vec!["B.64".into()],
    });
    let stage = fixture.tmp.path().join("campaign-prepare-baseline");
    let output = fixture.run(&spec, &stage, None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fixture.calls().len(), 2);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("分阶段计时"), "{stderr}");
    let timings: Value =
        serde_json::from_slice(&fs::read(stage.join("timings.json")).unwrap()).unwrap();
    assert_eq!(timings["version"], json!(1));
    assert_eq!(timings["mode"], json!("runner"));
    for phase in [
        "preflight",
        "prepare",
        "disk_digest",
        "pre_launch",
        "execute",
    ] {
        assert!(
            timings["phases"][phase]["seconds"].is_number(),
            "missing phase {phase}: {timings}"
        );
    }
    assert_eq!(timings["phases"]["preflight"]["count"], json!(2));
    assert_eq!(timings["phases"]["prepare"]["count"], json!(2));
    assert_eq!(timings["phases"]["pre_launch"]["count"], json!(2));
    assert_eq!(timings["phases"]["execute"]["count"], json!(2));
    let events = timings["events"].as_array().unwrap();
    let prepare_disk: Vec<_> = events
        .iter()
        .filter(|event| event["phase"] == "disk_digest" && event["stage"] == "prepare")
        .collect();
    assert_eq!(prepare_disk.len(), 2, "{timings}");
    assert_eq!(
        prepare_disk
            .iter()
            .filter(|event| event["cached"] == json!(false))
            .count(),
        1
    );
    assert_eq!(
        prepare_disk
            .iter()
            .filter(|event| event["cached"] == json!(true))
            .count(),
        1
    );
    let launch_disk: Vec<_> = events
        .iter()
        .filter(|event| event["phase"] == "disk_digest" && event["stage"] == "launch")
        .collect();
    assert_eq!(launch_disk.len(), 2, "{timings}");
    assert!(
        launch_disk
            .iter()
            .all(|event| event["cached"] == json!(false))
    );
    assert_eq!(timings["phases"]["disk_digest"]["full_hashes"], json!(3));
    assert_eq!(timings["phases"]["disk_digest"]["cache_hits"], json!(1));
}

#[test]
fn launch_rehash_detects_same_size_rewrite_with_preserved_mtime() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-rewrite-image");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_REWRITE_IMAGE", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(98));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("prepared test image changed"), "{stderr}");
    assert!(stderr.contains("content digest differs"), "{stderr}");
    assert!(fixture.calls().is_empty());
}

#[test]
fn launch_rejects_image_replaced_with_identical_content() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-replace-image");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_REPLACE_IMAGE", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(98));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("prepared test image changed"), "{stderr}");
    assert!(
        stderr.contains("file identity or metadata differs"),
        "{stderr}"
    );
    assert!(fixture.calls().is_empty());
}

#[test]
fn timing_view_is_opt_in_and_keeps_default_output_unchanged() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-timing-view");
    let output = fixture
        .command(&spec, &stage, None)
        .env("XTEST_TIMING", "1")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("分阶段计时"), "{stdout}");
    assert!(stderr.contains("分阶段计时："), "{stderr}");
    assert!(
        stderr.contains(&stage.join("timings.json").display().to_string()),
        "{stderr}"
    );
    for label in ["预检", "准备", "盘摘要", "启动前", "执行"] {
        assert!(stderr.contains(label), "missing `{label}`: {stderr}");
    }
    let timings: Value =
        serde_json::from_slice(&fs::read(stage.join("timings.json")).unwrap()).unwrap();
    assert_eq!(timings["phases"]["preflight"]["count"], json!(1));
    assert_eq!(timings["phases"]["prepare"]["count"], json!(1));
    assert_eq!(timings["phases"]["disk_digest"]["full_hashes"], json!(2));
    assert_eq!(timings["phases"]["disk_digest"]["cache_hits"], json!(0));
    assert_eq!(timings["phases"]["pre_launch"]["count"], json!(1));
    assert_eq!(timings["phases"]["execute"]["count"], json!(1));
}

#[test]
fn disk_baseline_cache_reuses_within_run_and_resets_between_runs() -> Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("disk.img");
    fs::write(&path, b"same image bytes")?;
    let mut timings = Timings::default();
    let mut cache = DiskDigestCache::default();
    let first = cache.baseline("rv", &path, &mut timings)?;
    assert_eq!(first.digest, sha256_hex(b"same image bytes"));
    let reused = cache.baseline("rv", &path, &mut timings)?;
    assert_eq!(reused, first);
    let rendered = timings.render(Path::new("timings.json"));
    assert!(
        rendered.contains("完整哈希 1 次，缓存命中 1 次"),
        "{rendered}"
    );

    let replacement = dir.path().join("replacement.img");
    fs::write(&replacement, b"same image bytes")?;
    fs::rename(&replacement, &path)?;
    let error = cache.baseline("rv", &path, &mut timings).unwrap_err();
    assert!(
        format!("{error:#}").contains("prepared test image changed"),
        "{error:#}"
    );

    let mut fresh_cache = DiskDigestCache::default();
    let mut fresh_timings = Timings::default();
    let fresh = fresh_cache.baseline("rv", &path, &mut fresh_timings)?;
    assert_eq!(fresh.digest, sha256_hex(b"same image bytes"));
    let rendered = fresh_timings.render(Path::new("timings.json"));
    assert!(
        rendered.contains("完整哈希 1 次，缓存命中 0 次"),
        "{rendered}"
    );

    fs::write(&path, b"same image bytes changed")?;
    let error = fresh_cache
        .baseline("rv", &path, &mut fresh_timings)
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("prepared test image changed"),
        "{error:#}"
    );
    Ok(())
}

#[test]
fn timing_write_uses_create_new_and_preserves_existing_targets() -> Result<()> {
    let dir = tempdir()?;
    let target = dir.path().join("target");
    fs::write(&target, b"keep")?;
    let link = dir.path().join("timings.json");
    std::os::unix::fs::symlink(&target, &link)?;
    let timings = Timings::default();
    assert!(
        timings
            .write(dir.path(), "timings.json", "full", "campaign", "plan")
            .is_err()
    );
    assert_eq!(fs::read(&target)?, b"keep");
    assert!(link.symlink_metadata()?.file_type().is_symlink());

    let path = timings.write(dir.path(), "timings-1.json", "full", "campaign", "plan")?;
    let content = fs::read(&path)?;
    let value: Value = serde_json::from_slice(&content)?;
    assert_eq!(value["version"], json!(1));
    assert!(
        timings
            .write(dir.path(), "timings-1.json", "full", "campaign", "plan")
            .is_err()
    );
    assert_eq!(fs::read(&path)?, content);
    Ok(())
}

#[test]
fn default_full_run_keeps_process_output_out_of_terminal_and_in_attempt_log() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-captured");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PROCESS_OUTPUT", "token-default")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("Campaign:"), "{stdout}");
    assert!(stdout.contains("测试完成（执行覆盖完整）"), "{stdout}");
    assert!(
        stdout.contains("通过 TPASS=1 TFAIL=0 TBROK=0 TCONF=0 TWARN=0 exit=0 rv.log:"),
        "{stdout}"
    );
    assert!(
        stdout.contains("结果：测试完成，全部用例通过或跳过（退出码 0）"),
        "{stdout}"
    );
    assert!(!stdout.contains("complete=True"), "{stdout}");
    assert!(!stdout.contains("complete=true"), "{stdout}");
    for stream in [&stdout, &stderr] {
        assert!(
            !stream.contains("launcher-stdout:token-default"),
            "{stream}"
        );
        assert!(
            !stream.contains("launcher-stderr:token-default"),
            "{stream}"
        );
    }
    let coverage = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
    assert!(coverage.conflicts.is_empty(), "{:?}", coverage.conflicts);
    let run_dir = stage.join(&coverage.assignments[0].run_id);
    let process_log = fs::read_to_string(run_dir.join(PROCESS_LOG)).unwrap();
    assert!(
        process_log.contains("launcher-stdout:token-default"),
        "{process_log}"
    );
    assert!(
        process_log.contains("launcher-stderr:token-default"),
        "{process_log}"
    );
    let raw = fs::read_to_string(run_dir.join("rv.log")).unwrap();
    assert!(raw.contains("RUN LTP CASE m1"), "{raw}");
    let summary: Value =
        serde_json::from_slice(&fs::read(run_dir.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary["complete"], json!(true));
    assert_eq!(summary["mode"], json!("full"));
    let manifest: Value =
        serde_json::from_slice(&fs::read(run_dir.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["run_id"], coverage.assignments[0].run_id);
    assert_eq!(manifest["mode"], json!("full"));
    assert!(run_dir.join("inputs.json").is_file());
}

#[test]
fn complete_run_with_tfail_exits_two_with_counts_line_and_report_consistency() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["good", "bad"]);
    let stage = fixture.tmp.path().join("campaign-tfail");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_TFAIL_CASES", "bad")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("测试完成（执行覆盖完整）"), "{stdout}");
    assert!(
        stdout.contains(
            "[rv musl] good: 通过 TPASS=1 TFAIL=0 TBROK=0 TCONF=0 TWARN=0 exit=0 rv.log:"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "[rv musl] bad: 失败 TPASS=0 TFAIL=1 TBROK=0 TCONF=0 TWARN=0 exit=33 rv.log:"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains("结果：测试完成，但存在测试失败（退出码 2）"),
        "{stdout}"
    );
    assert!(!stdout.contains("complete=True"), "{stdout}");
    assert!(!stderr.contains("complete=false"), "{stderr}");
    let coverage = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
    let run_dir = stage.join(&coverage.assignments[0].run_id);
    let raw = fs::read_to_string(run_dir.join("rv.log")).unwrap();
    assert!(raw.contains("\r\n"), "raw log should preserve CRLF endings");
    let line = raw
        .lines()
        .position(|line| line.contains("TFAIL"))
        .map(|index| index + 1)
        .expect("TFAIL line");
    let expected_line = format!("TFAIL rv.log:{line}: bad.c:42: TFAIL: bad failed");
    assert!(stdout.contains(&expected_line), "{stdout}");
    assert!(!stdout.contains('\x1b'), "{stdout}");
    let summary: Value =
        serde_json::from_slice(&fs::read(run_dir.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary["complete"], json!(true));
    let loaded = crate::import::load(&run_dir).unwrap();
    let report = presentation::render_run(&loaded);
    assert!(report.contains(&expected_line), "{report}");
    for report_line in report.lines().filter(|line| !line.trim().is_empty()) {
        assert!(
            stdout.contains(report_line),
            "report line `{report_line}` missing from run summary:\n{stdout}"
        );
    }
}

#[test]
fn timeout_incomplete_and_unparseable_evidence_exit_one_with_natural_summary() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A", "B"]);
    let stage = fixture.tmp.path().join("campaign-timeout-incomplete");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_TIMEOUT_CASES", "A")
        .env("FAKE_STOP_AFTER", "1")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("执行未完成（测试覆盖不完整）"), "{stdout}");
    assert!(stdout.contains("超时"), "{stdout}");
    assert!(stdout.contains("未运行"), "{stdout}");
    assert!(
        stdout.contains("结果：执行未完成、基础设施错误或证据异常（退出码 1）"),
        "{stdout}"
    );
    assert!(!stdout.contains("complete=false"), "{stdout}");
    assert!(stderr.contains("执行未完成（退出码 1）"), "{stderr}");
    assert!(!stderr.contains("complete=false"), "{stderr}");

    let stage = fixture.tmp.path().join("campaign-corrupt");
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_CORRUPT_MANIFEST", "1")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("证据无法解析"), "{stdout}");
    assert!(stdout.contains("（退出码 1）"), "{stdout}");
    assert!(stderr.contains("运行证据无法解析"), "{stderr}");
    assert!(stderr.contains("过程日志："), "{stderr}");
    assert!(!stdout.contains("complete=false"), "{stdout}");
}

#[test]
fn mixed_tconf_skipped_cases_still_exit_zero() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["pass", "skip"]);
    let stage = fixture.tmp.path().join("campaign-skip");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_TCONF_CASES", "skip")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("测试完成（执行覆盖完整）"), "{stdout}");
    assert!(
        stdout.contains("[rv musl] pass: 通过 TPASS=1 TFAIL=0 TBROK=0 TCONF=0 TWARN=0 exit=0"),
        "{stdout}"
    );
    assert!(
        stdout.contains("[rv musl] skip: 跳过 TPASS=0 TFAIL=0 TBROK=0 TCONF=1 TWARN=0 exit=32"),
        "{stdout}"
    );
    assert!(
        stdout.contains("结果：测试完成，全部用例通过或跳过（退出码 0）"),
        "{stdout}"
    );
    assert!(!stdout.contains("complete=True"), "{stdout}");
}

#[test]
fn verbose_run_echoes_process_output_to_stderr_and_keeps_attempt_log() {
    let fixture = Fixture::new();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    spec.verbose = true;
    let stage = fixture.tmp.path().join("campaign-verbose");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PROCESS_OUTPUT", "token-verbose")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.contains("launcher-stdout:token-verbose"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("launcher-stderr:token-verbose"),
        "{stdout}"
    );
    assert!(stderr.contains("launcher-stdout:token-verbose"), "{stderr}");
    assert!(stderr.contains("launcher-stderr:token-verbose"), "{stderr}");
    assert!(
        stderr.contains("[rv musl] 第 1/1 组：开始执行 1 个用例"),
        "{stderr}"
    );
    assert!(
        stderr.contains("[rv musl] 第 1/1 组：执行完成（退出码 0）"),
        "{stderr}"
    );
    let coverage = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
    let run_dir = stage.join(&coverage.assignments[0].run_id);
    let process_log = fs::read_to_string(run_dir.join(PROCESS_LOG)).unwrap();
    assert!(
        process_log.contains("launcher-stdout:token-verbose"),
        "{process_log}"
    );
    assert!(
        process_log.contains("launcher-stderr:token-verbose"),
        "{process_log}"
    );
    assert!(run_dir.join("manifest.json").is_file());
    assert!(run_dir.join("summary.json").is_file());
    assert!(run_dir.join("rv.log").is_file());
}

#[test]
fn resolve_results_dir_creates_canonicalizes_and_rejects_invalid_paths() {
    let tmp = tempdir().unwrap();
    let nested = tmp.path().join("missing/parent/results");
    let resolved = resolve_results_dir(&nested).unwrap();
    assert!(resolved.is_dir());
    assert_eq!(resolved, nested.canonicalize().unwrap());

    let real = tmp.path().join("real-root");
    fs::create_dir_all(&real).unwrap();
    let link = tmp.path().join("alias-root");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let via_link = resolve_results_dir(&link.join("child")).unwrap();
    assert_eq!(via_link, real.join("child").canonicalize().unwrap());

    let file = tmp.path().join("results-file");
    fs::write(&file, b"not a directory").unwrap();
    assert!(resolve_results_dir(&file).is_err());
    assert!(resolve_results_dir(&file.join("child")).is_err());
}

#[test]
fn default_progress_reports_group_counts_and_elapsed_on_stderr_only() {
    let fixture = Fixture::new();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A", "B"]);
    spec.invocations.push(InvocationSpec {
        arch: "la".into(),
        libc: Some("glibc".into()),
        cases: vec!["C".into()],
    });
    let stage = fixture.tmp.path().join("campaign-progress");
    let output = fixture.run(&spec, &stage, None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("[rv musl] 第 1/2 组：开始执行 2 个用例"),
        "{stderr}"
    );
    assert!(
        stderr.contains("[rv musl] 第 1/2 组：执行完成（退出码 0）"),
        "{stderr}"
    );
    assert!(
        stderr.contains("[la glibc] 第 2/2 组：开始执行 1 个用例"),
        "{stderr}"
    );
    assert!(
        stderr.contains("[la glibc] 第 2/2 组：执行完成（退出码 0）"),
        "{stderr}"
    );
    assert!(stderr.contains("耗时 "), "{stderr}");
    assert!(stdout.contains("Campaign:"), "{stdout}");
    assert!(stdout.contains("测试完成（执行覆盖完整）"), "{stdout}");
    assert!(!stdout.contains("第 1/2 组"), "{stdout}");
    assert!(!stdout.contains("开始执行"), "{stdout}");
    assert!(!stdout.contains("耗时"), "{stdout}");

    let full = fixture.spec("full", "rv", None, &[]);
    let full_stage = fixture.tmp.path().join("campaign-full-progress");
    let output = fixture.run(&full, &full_stage, None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("[rv full] 第 1/1 组：开始执行 4 个用例"),
        "{stderr}"
    );
    assert!(
        stderr.contains("[rv full] 第 1/1 组：执行完成（退出码 0）"),
        "{stderr}"
    );
    assert!(stderr.contains("耗时 "), "{stderr}");
    assert!(!stdout.contains("[rv full] 第 1/1 组"), "{stdout}");
    assert!(!stdout.contains("耗时"), "{stdout}");
}

#[test]
fn quiet_suppresses_progress_and_verbose_keeps_process_log_contract() {
    let fixture = Fixture::new();
    let mut spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    let stage = fixture.tmp.path().join("campaign-quiet");
    let output = fixture
        .command(&spec, &stage, None)
        .env("HELPER_QUIET", "1")
        .env("FAKE_PROCESS_OUTPUT", "token-quiet")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("Campaign:"), "{stdout}");
    assert!(stdout.contains("测试完成（执行覆盖完整）"), "{stdout}");
    assert!(!stderr.contains("第 1/1 组"), "{stderr}");
    assert!(!stderr.contains("开始执行"), "{stderr}");
    assert!(!stderr.contains("耗时"), "{stderr}");
    assert!(!stderr.contains("launcher-stdout:token-quiet"), "{stderr}");

    spec.verbose = true;
    let both_stage = fixture.tmp.path().join("campaign-quiet-verbose");
    let output = fixture
        .command(&spec, &both_stage, None)
        .env("HELPER_QUIET", "1")
        .env("FAKE_PROCESS_OUTPUT", "token-both")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("Campaign:"), "{stdout}");
    assert!(stdout.contains("测试完成（执行覆盖完整）"), "{stdout}");
    assert!(!stdout.contains("launcher-stdout:token-both"), "{stdout}");
    assert!(stderr.contains("launcher-stdout:token-both"), "{stderr}");
    assert!(stderr.contains("launcher-stderr:token-both"), "{stderr}");
    assert!(!stderr.contains("第 1/1 组"), "{stderr}");
    assert!(!stderr.contains("开始执行"), "{stderr}");
    assert!(!stderr.contains("耗时"), "{stderr}");
}

#[test]
fn internal_quiet_execution_suppresses_default_progress() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    let stage = fixture.tmp.path().join("campaign-internal-quiet");
    let output = fixture
        .command(&spec, &stage, None)
        .env("HELPER_INTERNAL_QUIET", "1")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("Campaign:"), "{stdout}");
    assert!(!stdout.contains("测试完成"), "{stdout}");
    assert!(!stdout.contains("第 1/1 组"), "{stdout}");
    assert!(stderr.contains("Campaign:"), "{stderr}");
    assert!(stderr.contains("测试完成（执行覆盖完整）"), "{stderr}");
    assert!(!stderr.contains("第 1/1 组"), "{stderr}");
    assert!(!stderr.contains("开始执行"), "{stderr}");
    assert!(!stderr.contains("耗时"), "{stderr}");
}

#[test]
fn failed_run_reports_process_log_path_and_error_summary() {
    let fixture = Fixture::new();
    let spec = fixture.spec("runner", "rv", Some("musl"), &["A"]);
    let stage = fixture.tmp.path().join("campaign-captured-failure");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PROCESS_OUTPUT", "token-failure")
        .env("FAKE_LAUNCH_FAIL", "3")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stdout.contains("launcher-stdout:token-failure"),
        "{stdout}"
    );
    assert!(
        !stderr.contains("launcher-stdout:token-failure"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("launcher-stderr:token-failure"),
        "{stderr}"
    );
    let coverage = Campaign::open(&stage).unwrap().rebuild(&stage).unwrap();
    let run_dir = stage.join(&coverage.assignments[0].run_id);
    let log_path = run_dir.join(PROCESS_LOG);
    let process_log = fs::read_to_string(&log_path).unwrap();
    assert!(
        process_log.contains("launcher-stdout:token-failure"),
        "{process_log}"
    );
    assert!(
        process_log.contains("launcher-stderr:token-failure"),
        "{process_log}"
    );
    assert!(process_log.contains("fake launch failure"), "{process_log}");
    assert!(stderr.contains("执行未完成（退出码 1）"), "{stderr}");
    assert!(stderr.contains("fake launch failure"), "{stderr}");
    assert!(stderr.contains(&log_path.display().to_string()), "{stderr}");
    assert!(!stderr.contains("complete=false"), "{stderr}");
    assert!(
        stdout.contains("结果：执行未完成、基础设施错误或证据异常（退出码 1）"),
        "{stdout}"
    );
    assert!(!stdout.contains("complete=false"), "{stdout}");
}

#[test]
fn full_campaign_records_both_libcs_and_rejects_partial_recovery() {
    let fixture = Fixture::new();
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-full");
    let output = fixture.run(&spec, &stage, None);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let campaign = Campaign::open(&stage).unwrap();
    assert_eq!(campaign.plan.mode, "full");
    let coverage = campaign.rebuild(&stage).unwrap();
    assert!(coverage.conflicts.is_empty(), "{:?}", coverage.conflicts);
    assert_eq!((coverage.started, coverage.statuses), (4, 4));
    assert_eq!(
        coverage
            .positions
            .iter()
            .map(|position| (position.libc.as_str(), position.name.as_str()))
            .collect::<Vec<_>>(),
        [
            ("musl", "m1"),
            ("musl", "m2"),
            ("glibc", "g1"),
            ("glibc", "g2")
        ]
    );

    let partial = fixture.tmp.path().join("campaign-full-partial");
    let output = fixture
        .command(&spec, &partial, None)
        .env("FAKE_STOP_AFTER", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("执行未完成（退出码 1）"), "{stderr}");
    assert!(!stderr.contains("complete=false"), "{stderr}");
    assert!(stderr.contains("过程日志："), "{stderr}");
    assert!(stderr.contains("process.log"), "{stderr}");
    assert!(stdout.contains("执行未完成（测试覆盖不完整）"), "{stdout}");
    assert!(stdout.contains("未运行"), "{stdout}");
    assert!(!stdout.contains("complete=false"), "{stdout}");
    assert_eq!(fixture.calls().len(), 2);
    let partial_campaign = Campaign::open(&partial).unwrap();
    let partial_coverage = partial_campaign.rebuild(&partial).unwrap();
    assert_eq!(
        (partial_coverage.started, partial_coverage.statuses),
        (1, 1)
    );
    let recover_stage = fixture.tmp.path().join("campaign-full-recover");
    let recovery = fixture.run(&spec, &recover_stage, Some(&partial));
    assert_eq!(recovery.status.code(), Some(98));
    assert!(
        String::from_utf8_lossy(&recovery.stderr).contains("cannot filter a full invocation"),
        "{}",
        String::from_utf8_lossy(&recovery.stderr)
    );
    assert_eq!(
        fixture.calls().len(),
        2,
        "partial full recovery must not relaunch"
    );
    assert_eq!(
        partial_campaign
            .rebuild(&partial)
            .unwrap()
            .assignments
            .len(),
        1
    );
}

#[test]
fn run_spec_defaults_legacy_json_and_rejects_unknown_profile() {
    let legacy = r#"{
            "mode": "runner",
            "invocations": [{"arch": "rv", "libc": "musl", "cases": ["A"]}],
            "inputs": [],
            "patches": [],
            "timeout": null
        }"#;
    let spec: RunSpec = serde_json::from_str(legacy).unwrap();
    assert_eq!(spec.profile, None);
    assert!(!spec.timing_exclusive);
    assert!(!spec.verbose);
    let value = serde_json::to_value(&spec).unwrap();
    assert_eq!(value["profile"], json!(null));
    assert_eq!(value["timing_exclusive"], json!(false));
    assert_eq!(value["verbose"], json!(false));

    let mut contest_json = value.clone();
    contest_json["profile"] = json!("contest");
    contest_json["timing_exclusive"] = json!(true);
    let contest: RunSpec = serde_json::from_value(contest_json).unwrap();
    assert_eq!(contest.profile.as_deref(), Some("contest"));
    assert!(contest.timing_exclusive);

    let mut invalid_json = value;
    invalid_json["profile"] = json!("quick");
    let error = serde_json::from_value::<RunSpec>(invalid_json).unwrap_err();
    assert!(error.to_string().contains("invalid LTP profile"));

    let mut invalid = spec;
    invalid.profile = Some("quick".into());
    let tmp = tempdir().unwrap();
    let error = execute_in(
        tmp.path(),
        &invalid,
        None,
        Some("task".into()),
        tmp.path().join("stage"),
    )
    .unwrap_err();
    assert!(error.to_string().contains("invalid LTP profile"));
}

fn assignment_inputs(stage: &Path) -> (Value, Value) {
    let campaign = Campaign::open(stage).unwrap();
    let coverage = campaign.rebuild(stage).unwrap();
    let run = stage.join(&coverage.assignments[0].run_id);
    let inputs: Value =
        serde_json::from_slice(&fs::read(run.join("inputs.json")).unwrap()).unwrap();
    let manifest: Value =
        serde_json::from_slice(&fs::read(run.join("manifest.json")).unwrap()).unwrap();
    (inputs, manifest)
}

#[test]
fn expired_probe_deadline_prevents_launch() {
    let result = run_supervised_with(Command::new("true"), Some(Instant::now()), |_| {
        panic!("expired probe must not start")
    });
    assert!(result.unwrap_err().to_string().contains("probe timeout"));
}

#[test]
fn running_probe_is_terminated_and_reported_at_deadline() {
    let deadline = Instant::now() + Duration::from_millis(50);
    let result = run_supervised_with(
        {
            let mut command = Command::new("sleep");
            command.arg("5");
            command
        },
        Some(deadline),
        Command::spawn,
    );
    assert!(Instant::now() < deadline + Duration::from_secs(1));
    assert!(result.unwrap_err().to_string().contains("probe timeout"));
}

#[test]
fn probe_preparation_archives_source_guest_and_cflags() -> Result<()> {
    let fixture = Fixture::new();
    let spec = fixture.spec("probe", "rv", Some("musl"), &[]);
    let c_out = fixture.tmp.path().join("probe-c");
    let options = ProbeOptions {
        source: PathBuf::from("probe.c"),
        guest: false,
        cflags: vec!["-std=c11".into(), "-Werror".into()],
    };
    let mut context = RunContext::default();
    prepare_invocation(
        &fixture.repo,
        &spec,
        &spec.invocations[0],
        &c_out,
        PrepareOptions {
            parent_run_id: Some("task-1"),
            quiet: false,
            worktree_to_stdout: false,
            probe: Some(&options),
        },
        &mut context,
    )?;
    let inputs: Value = serde_json::from_slice(&fs::read(c_out.join("inputs.json"))?)?;
    let archived = &inputs["replay"]["probe"];
    assert_eq!(archived["file"], "probe.c");
    assert_eq!(archived["cflags"], json!(["-std=c11", "-Werror"]));
    assert_eq!(
        fs::read(c_out.join("probe.c"))?,
        fs::read(fixture.repo.join("probe.c"))?
    );
    assert_eq!(inputs["source_checks"]["prepared"], "verified");
    assert_eq!(inputs["image_sha256"].as_str().map(str::len), Some(64));

    let guest_out = fixture.tmp.path().join("probe-guest");
    let guest = ProbeOptions {
        source: PathBuf::from("probe.c"),
        guest: true,
        cflags: vec![],
    };
    let mut guest_context = RunContext::default();
    prepare_invocation(
        &fixture.repo,
        &spec,
        &spec.invocations[0],
        &guest_out,
        PrepareOptions {
            parent_run_id: Some("task-1"),
            quiet: false,
            worktree_to_stdout: false,
            probe: Some(&guest),
        },
        &mut guest_context,
    )?;
    let guest_inputs: Value = serde_json::from_slice(&fs::read(guest_out.join("inputs.json"))?)?;
    assert_eq!(guest_inputs["replay"], json!({"libc": "musl", "cases": []}));
    assert_eq!(
        guest_inputs["guest_sha256"],
        json!(sha256_hex(&fs::read(fixture.repo.join("probe.c"))?))
    );
    assert_eq!(
        fs::read(guest_out.join("guest.sh"))?,
        fs::read(fixture.repo.join("probe.c"))?
    );
    Ok(())
}

#[test]
fn prepared_inputs_record_profile_and_timing_exclusive() {
    let fixture = Fixture::new();
    let mut spec = fixture.spec("full", "rv", None, &[]);
    spec.profile = Some("contest".into());
    spec.timing_exclusive = true;
    let out = fixture.tmp.path().join("prepared-inputs");
    let mut context = RunContext::default();
    prepare_invocation(
        &fixture.repo,
        &spec,
        &spec.invocations[0],
        &out,
        PrepareOptions {
            parent_run_id: Some("task-1"),
            quiet: false,
            worktree_to_stdout: false,
            probe: None,
        },
        &mut context,
    )
    .unwrap();
    let inputs: Value =
        serde_json::from_slice(&fs::read(out.join("inputs.json")).unwrap()).unwrap();
    assert_eq!(inputs["profile"], json!("contest"));
    assert_eq!(inputs["timing_exclusive"], json!(true));
}

#[test]
fn profile_reaches_inputs_manifest_and_container_environment() {
    let fixture = Fixture::new();
    let plans = fixture.tmp.path().join("plans.jsonl");
    let mut spec = fixture.spec("full", "rv", None, &[]);
    spec.profile = Some("contest".into());
    let stage = fixture.tmp.path().join("campaign-profile");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PLAN_LOG", &plans)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let plan_log: Vec<Value> = fs::read_to_string(&plans)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(plan_log.len(), 1);
    assert_eq!(plan_log[0]["LTP_PROFILE"], json!("contest"));
    let calls = fixture.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["ltp_profile"], json!("contest"));
    let (inputs, manifest) = assignment_inputs(&stage);
    assert_eq!(inputs["profile"], json!("contest"));
    assert_eq!(inputs["timing_exclusive"], json!(false));
    assert_eq!(inputs["resources"]["LTP_PROFILE"], json!("contest"));
    assert_eq!(manifest["profile"], json!("contest"));
    assert_eq!(manifest["timing_exclusive"], json!(false));
    assert_eq!(manifest["resources"]["LTP_PROFILE"], json!("contest"));
    assert_eq!(manifest["environment"]["LTP_PROFILE"], json!("contest"));
}

#[test]
fn default_profile_and_timing_keep_full_behavior_without_ltp_profile() {
    let fixture = Fixture::new();
    let plans = fixture.tmp.path().join("plans.jsonl");
    let spec = fixture.spec("full", "rv", None, &[]);
    let stage = fixture.tmp.path().join("campaign-default-profile");
    let output = fixture
        .command(&spec, &stage, None)
        .env("FAKE_PLAN_LOG", &plans)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let plan_log: Vec<Value> = fs::read_to_string(&plans)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(plan_log.len(), 1);
    assert_eq!(plan_log[0]["LTP_PROFILE"], json!(null));
    let calls = fixture.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["ltp_profile"], json!(null));
    let (inputs, manifest) = assignment_inputs(&stage);
    assert_eq!(inputs["profile"], json!(null));
    assert_eq!(inputs["timing_exclusive"], json!(false));
    assert!(
        !inputs["resources"]
            .as_object()
            .unwrap()
            .contains_key("LTP_PROFILE")
    );
    assert_eq!(manifest["profile"], json!("full"));
    assert_eq!(manifest["timing_exclusive"], json!(false));
    assert!(
        !manifest["resources"]
            .as_object()
            .unwrap()
            .contains_key("LTP_PROFILE")
    );
    assert_eq!(manifest["environment"]["LTP_PROFILE"], json!(null));
}

#[test]
fn timing_exclusive_selects_exclusive_lease_while_default_remains_normal() {
    let fixture = Fixture::new();
    let pool = host_pool_at(&fixture.resources).unwrap();
    let normal = pool
        .try_acquire_vm(VmRequest::normal(1024, PortRequest::Disabled))
        .unwrap();

    let mut exclusive = fixture.spec("full", "rv", None, &[]);
    exclusive.timing_exclusive = true;
    let exclusive_stage = fixture.tmp.path().join("campaign-timing-exclusive");
    let output = fixture
        .command(&exclusive, &exclusive_stage, None)
        .env("MEM", "64M")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(98));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("normal VM tasks are active"), "{stderr}");
    assert!(fixture.calls().is_empty());

    let normal_spec = fixture.spec("full", "rv", None, &[]);
    let normal_stage = fixture.tmp.path().join("campaign-normal-lease");
    let output = fixture
        .command(&normal_spec, &normal_stage, None)
        .env("MEM", "64M")
        .output()
        .unwrap();
    drop(normal);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fixture.calls().len(), 1);
}
