use std::{
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use serde_json::{Value, json};
use tempfile::TempDir;
use xtest::{
    campaign::Campaign,
    resources::{PortRequest, ResourceConfig, ResourcePool, VmRequest},
    store::{RULES, Store},
};

fn infer_run_plan(args: &[&str]) -> Option<String> {
    let start = args.iter().position(|arg| *arg == "run")?;
    let mut libc = "all";
    let mut cases = Vec::new();
    let mut seen_arch = false;
    let mut index = start + 1;
    while index < args.len() {
        match args[index] {
            "--libc" => {
                index += 1;
                if let Some(value) = args.get(index) {
                    libc = value;
                }
            }
            "--timeout" | "--input" | "--patch" | "--results-dir" | "--recover" => {
                index += 1;
            }
            value if value.starts_with('-') => {}
            value => {
                if seen_arch {
                    cases.push(value.to_owned());
                } else {
                    seen_arch = true;
                }
            }
        }
        index += 1;
    }
    let mut plan = json!({"musl": ["m1", "m2"], "glibc": ["g1", "g2"]});
    let libcs: &[&str] = match libc {
        "musl" => &["musl"],
        "glibc" => &["glibc"],
        _ => &["musl", "glibc"],
    };
    for name in libcs {
        let names = plan[*name].as_array_mut().unwrap();
        for case in &cases {
            if !names
                .iter()
                .any(|value| value.as_str() == Some(case.as_str()))
            {
                names.push(json!(case));
            }
        }
    }
    Some(serde_json::to_string(&plan).unwrap())
}

const FAKE_CONTAINER: &str = r#"#!/usr/bin/env bash
set -euo pipefail
if [[ ${1:-} == --print-image ]]; then
    echo "starryos-dev:test"
    exit 0
fi
exec "$@"
"#;

const FAKE_FULL_RUN: &str = r#####"import hashlib, json, os, signal, sys, time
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
    print(json.dumps(plan), flush=True)
    raise SystemExit(0)

if len(sys.argv) == 5 and sys.argv[1] == "--run":
    arch, revision, container = sys.argv[2:]
    out = Path(os.environ.get("CONTAINER_TEST_RESULTS_DIR") or "/test-results")
    inputs = json.loads((out / "inputs.json").read_text())
    if os.environ.get("FAKE_PROBE_LEGACY"):
        raise SystemExit(0)
    if calls := os.environ.get("FAKE_CALL_LOG"):
        with open(calls, "a", encoding="utf-8") as stream:
            stream.write(json.dumps({
                "arch": arch,
                "run_id": inputs["run_id"],
                "cases": (inputs.get("replay") or {}).get("cases", []),
                "ltp_profile": os.environ.get("LTP_PROFILE"),
            }) + "\n")
    if os.environ.get("FAKE_BLOCK_ARCH") == arch:
        ready = os.environ.get("FAKE_BLOCK_READY")
        if ready:
            Path(ready).write_text("ready")
        release = os.environ.get("FAKE_BLOCK_RELEASE")
        if release:
            while not Path(release).exists():
                time.sleep(0.02)
    if noise := os.environ.get("FAKE_PROCESS_OUTPUT"):
        print(f"launcher-stdout:{noise}", flush=True)
        print(f"launcher-stderr:{noise}", file=sys.stderr, flush=True)
    if os.environ.get("FAKE_LAUNCH_FAIL"):
        print("fake launch failure", file=sys.stderr)
        raise SystemExit(int(os.environ["FAKE_LAUNCH_FAIL"]))
    if os.environ.get("FAKE_LAUNCH_FAIL_ARCH") == arch:
        print(f"fake {arch} launch failure", file=sys.stderr)
        raise SystemExit(int(os.environ.get("FAKE_LAUNCH_FAIL", "1")))
    replay = inputs.get("replay")
    is_probe = replay is not None and ("probe" in replay or "guest_sha256" in inputs)
    probe_libc = replay.get("libc") if replay else None
    expected = inputs.get("planned_expected")
    libcs = {replay["libc"]: replay["cases"]} if replay else expected
    replay_data = b"fake replay image"
    if replay is not None:
        (out / "replay.img").write_bytes(replay_data)
    manifest = {
        "run_id": inputs["run_id"],
        "revision": revision,
        "source_tree": inputs["source_tree"],
        "arch": arch,
        "mode": "guest" if is_probe else ("runner" if replay else "full"),
        "expected": expected,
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
        "profile": "full",
        "contest_manifest_sha256": None,
        "timing_exclusive": bool(inputs.get("timing_exclusive")),
        "environment": {"SNAPSHOT": "y", "LTP_PROFILE": None},
        "source_verified": True,
        "source_conflict": False,
        "container": container,
    }
    if is_probe:
        manifest.update({
            "launch_check": "passed",
            "qemu_command": ["-snapshot"],
            "artifact_conflicts": [],
        })
    if (
        os.environ.get("FAKE_CORRUPT_MANIFEST")
        or os.environ.get("FAKE_CORRUPT_MANIFEST_ARCH") == arch
    ):
        (out / "manifest.json").write_text("{not json")
    else:
        (out / "manifest.json").write_text(json.dumps(manifest, indent=2))
    if is_probe:
        if os.environ.get("FAKE_PROBE_CANCEL"):
            def stop(signum, frame):
                cleanup = os.environ.get("FAKE_CLEANUP")
                if cleanup:
                    Path(cleanup).write_text("cleaned")
                raise SystemExit(128 + signum)
            signal.signal(signal.SIGTERM, stop)
            signal.signal(signal.SIGINT, stop)
            ready = os.environ.get("FAKE_READY")
            if ready:
                Path(ready).write_text("ready")
            while True:
                time.sleep(0.1)
        probe_archive = replay.get("probe") if replay else None
        if probe_archive:
            cflags = probe_archive.get(
                "cflags", ["-std=gnu11", "-O2", "-static", "-pthread"]
            )
            compile = {
                "arch": arch,
                "libc": probe_libc,
                "command": [
                    "cc",
                    *cflags,
                    probe_archive.get("file", "probe.c"),
                    "-o",
                    "probe",
                ],
                "log": "compile.log",
            }
            if fail := os.environ.get("FAKE_PROBE_COMPILE_FAIL"):
                compile["exit"] = 1
                compile["error"] = "fake compile failed" if fail == "1" else fail
                (out / "compile.json").write_text(json.dumps(compile, indent=2) + "\n")
                (out / "compile.log").write_text(compile["error"] + "\n")
                print(compile["error"], file=sys.stderr, flush=True)
                raise SystemExit(1)
            compile["exit"] = 0
            compile["binary_sha256"] = "c" * 64
            (out / "compile.json").write_text(json.dumps(compile, indent=2) + "\n")
            (out / "compile.log").write_text("compiled\n")
        statuses = [
            int(value)
            for value in os.environ.get("FAKE_PROBE_GUEST_STATUS", "0").split(",")
            if value
        ]
        if os.environ.get("FAKE_PROBE_FAIL_TARGET") == f"{arch}/{probe_libc}":
            statuses = [1]
        log_lines = [f"REPLAY_STATUS={status}" for status in statuses]
        if extra := os.environ.get("FAKE_PROBE_LINES"):
            log_lines.append(extra)
        if not os.environ.get("FAKE_PROBE_MISSING_LOG"):
            (out / f"{arch}.log").write_text("\n".join(log_lines) + "\n")
        summary_errors = []
        if any(status != 0 for status in statuses):
            summary_errors.append(f"unexpected guest status: {statuses}")
        for error in os.environ.get("FAKE_PROBE_SUMMARY_ERRORS", "").split(";"):
            if error:
                summary_errors.append(error)
        complete = not summary_errors and all(status == 0 for status in statuses)
        if not os.environ.get("FAKE_PROBE_MISSING_SUMMARY"):
            summary = {
                "mode": manifest["mode"],
                "complete": complete,
                "host_exit": 0,
                "guest_status": statuses,
                "errors": summary_errors,
                "stalls": [],
            }
            (out / "summary.json").write_text(json.dumps(summary, indent=2))
        if override := os.environ.get("FAKE_PROBE_EXIT"):
            raise SystemExit(int(override))
        raise SystemExit(0 if complete else 1)
    fail_cases = {n for n in os.environ.get("FAKE_TFAIL_CASES", "").split(",") if n}
    skip_cases = {n for n in os.environ.get("FAKE_TCONF_CASES", "").split(",") if n}
    limit = int(os.environ.get("FAKE_STOP_AFTER", "0"))
    lines = []
    stats = {}
    started = 0
    for libc in ("musl", "glibc"):
        if libc not in libcs:
            continue
        names = libcs[libc]
        lines.append(f"#### OS COMP TEST GROUP START ltp-{libc} ####")
        count = 0
        nonzero = 0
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
            lines.append(f"FAIL LTP CASE {name} : {status}")
            started += 1
            count += 1
            nonzero += int(status != 0)
        lines.append(f"#### OS COMP TEST GROUP END ltp-{libc} ####")
        stats[libc] = {
            "expected": len(names),
            "started": count,
            "statuses": count,
            "nonzero": nonzero,
            "timeouts": 0,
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
        lines.append("#### OS COMP TEST GROUP START unixbench-musl ####")
        lines.append("#### OS COMP TEST GROUP END unixbench-musl ####")
    (out / f"{arch}.log").write_text("\n".join(lines) + "\n")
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
"#####;

struct Harness {
    _tmp: TempDir,
    repo: PathBuf,
    bin: PathBuf,
    xdg: PathBuf,
    resources: PathBuf,
}

impl Harness {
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
        fs::write(repo.join("scripts/fixture.txt"), "# placeholder\n").unwrap();
        fs::write(repo.join("probe.c"), "int main(void) { return 0; }\n").unwrap();
        fs::create_dir_all(repo.join("tests/probes")).unwrap();
        fs::write(
            repo.join("tests/probes/pipe-atomicity.c"),
            "int main(void) { return 0; }\n",
        )
        .unwrap();
        fs::write(
            repo.join("tests/probes/unix_abstract_bind_regression.c"),
            "int main(void) { return 0; }\n",
        )
        .unwrap();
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
            _tmp: tmp,
            repo,
            bin,
            xdg,
            resources,
        }
    }

    fn command(&self, args: &[&str], envs: &[(&str, &str)]) -> Command {
        let path = format!(
            "{}:{}",
            self.bin.display(),
            env::var("PATH").unwrap_or_default()
        );
        let plan = infer_run_plan(args);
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
            .env_remove("FAKE_TFAIL_CASES")
            .env_remove("FAKE_TCONF_CASES")
            .env_remove("FAKE_STOP_AFTER")
            .env_remove("FAKE_PROCESS_OUTPUT")
            .env_remove("FAKE_CORRUPT_MANIFEST")
            .env_remove("FAKE_CORRUPT_MANIFEST_ARCH")
            .env_remove("FAKE_LAUNCH_FAIL")
            .env_remove("FAKE_LAUNCH_FAIL_ARCH")
            .env_remove("FAKE_BLOCK_ARCH")
            .env_remove("FAKE_BLOCK_READY")
            .env_remove("FAKE_BLOCK_RELEASE")
            .env_remove("FAKE_CALL_LOG")
            .env_remove("XTEST_HEARTBEAT_INTERVAL_SECS")
            .env_remove("FAKE_PLAN_JSON")
            .env_remove("FAKE_PLAN_JSON_RV")
            .env_remove("FAKE_PLAN_JSON_LA")
            .env_remove("FAKE_PLAN_LOG")
            .env_remove("FAKE_PLAN_SIGNAL")
            .env_remove("FAKE_PLAN_FAIL")
            .env_remove("FAKE_PLAN_INVALID")
            .env_remove("FAKE_PROBE_CANCEL")
            .env_remove("FAKE_READY")
            .env_remove("FAKE_CLEANUP")
            .env_remove("FAKE_PROBE_COMPILE_FAIL")
            .env_remove("FAKE_PROBE_GUEST_STATUS")
            .env_remove("FAKE_PROBE_FAIL_TARGET")
            .env_remove("FAKE_PROBE_MISSING_LOG")
            .env_remove("FAKE_PROBE_MISSING_SUMMARY")
            .env_remove("FAKE_PROBE_LINES")
            .env_remove("FAKE_PROBE_SUMMARY_ERRORS")
            .env_remove("FAKE_PROBE_EXIT")
            .env_remove("FAKE_PROBE_LEGACY");
        if let Some(plan) = plan {
            command.env("FAKE_PLAN_JSON", plan);
        }
        for (key, value) in envs {
            command.env(key, value);
        }
        command
    }

    fn xtest(&self, args: &[&str], envs: &[(&str, &str)]) -> Output {
        self.command(args, envs).output().unwrap()
    }

    fn run_output_command(&self, line: &str) -> Output {
        let mut words = line.split_whitespace();
        assert_eq!(words.next(), Some("xtest"), "{line}");
        let args: Vec<_> = words.collect();
        self.xtest(&args, &[])
    }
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

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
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
    let text = stdout(output);
    assert!(!text.contains('\x1b'), "stdout contains ANSI: {text}");
    validate_with_jq(&text);
    for marker in [
        "Campaign:",
        "Evidence:",
        "证据目录：",
        "开始分片",
        "扫描覆盖：",
        "结果：",
        "已导入：",
        "运行 ID：",
        "开始执行",
        "耗时 ",
        "索引导入失败：",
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

fn output_ids(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            line.strip_prefix("运行 ID：")
                .map(|id| id.trim().to_owned())
        })
        .collect()
}

fn report_commands(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with("xtest ") && line.contains(" report "))
        .map(str::to_owned)
        .collect()
}

fn campaign_path(text: &str) -> PathBuf {
    text.lines()
        .find_map(|line| line.strip_prefix("Campaign: ").map(PathBuf::from))
        .expect("Campaign line")
}

fn sqlite_files(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if !root.exists() {
        return found;
    }
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.to_string_lossy().ends_with(".sqlite3") {
                found.push(path);
            }
        }
    }
    found
}

fn assert_success(output: &Output, context: &str) {
    assert!(
        output.status.success(),
        "{context}: status={}\nstdout={}\nstderr={}",
        output.status,
        stdout(output),
        stderr(output)
    );
}

#[test]
fn run_auto_imports_and_printed_report_command_works() {
    let harness = Harness::new();
    let output = harness.xtest(&["run", "rv", "--libc", "musl", "good"], &[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    assert!(out.contains("通过 TPASS=1"), "{out}");
    assert!(out.contains("rv.log:"), "{out}");
    let ids = output_ids(&out);
    assert_eq!(ids.len(), 1, "{out}");
    let commands = report_commands(&out);
    assert_eq!(commands, [format!("xtest report {}", ids[0])], "{out}");
    assert!(!commands[0].contains("--db"), "{out}");
    assert!(!sqlite_files(&harness.xdg).is_empty());

    let report = harness.run_output_command(&commands[0]);
    assert_success(&report, "report from printed command");
    let reported = stdout(&report);
    assert!(reported.contains(&format!("运行 {}", ids[0])), "{reported}");
    assert!(reported.contains("[rv musl] good: 通过"), "{reported}");
    assert!(reported.contains("rv.log:"), "{reported}");

    let json = harness.xtest(&["--json", "report", &ids[0]], &[]);
    assert_success(&json, "single report json");
    let value: Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(value["schema_version"], json!(1));
    assert_eq!(value["data"]["id"], json!(ids[0]));
    assert_eq!(value["data"]["attempts"][0]["name"], json!("good"));
    assert_eq!(value["data"]["attempts"][0]["outcome"], json!("passing"));
}

#[test]
fn test_failure_exit_two_still_auto_imports_and_reports() {
    let harness = Harness::new();
    let output = harness.xtest(
        &["run", "rv", "--libc", "musl", "good", "bad"],
        &[("FAKE_TFAIL_CASES", "bad")],
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    assert!(
        out.contains("结果：测试完成，但存在测试失败（退出码 2）"),
        "{out}"
    );
    assert!(out.contains("失败 TPASS=0 TFAIL=1"), "{out}");
    assert!(out.contains("TFAIL rv.log:"), "{out}");
    let ids = output_ids(&out);
    assert_eq!(ids.len(), 1, "{out}");
    let commands = report_commands(&out);
    assert_eq!(commands.len(), 1, "{out}");

    let report = harness.run_output_command(&commands[0]);
    assert_success(&report, "report failed run");
    let reported = stdout(&report);
    assert!(reported.contains("[rv musl] bad: 失败"), "{reported}");
    assert!(reported.contains("TFAIL rv.log:"), "{reported}");
}

#[test]
fn custom_db_is_used_for_import_and_repeated_in_report_command() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("custom/index.sqlite3");
    let db_arg = db.display().to_string();
    let output = harness.xtest(
        &["--db", &db_arg, "run", "rv", "--libc", "musl", "good"],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    let ids = output_ids(&out);
    assert_eq!(ids.len(), 1, "{out}");
    let commands = report_commands(&out);
    assert_eq!(
        commands,
        [format!("xtest --db {db_arg} report {}", ids[0])],
        "{out}"
    );
    assert!(db.is_file(), "custom db file was not written");
    assert!(sqlite_files(&harness.xdg).is_empty());

    let report = harness.run_output_command(&commands[0]);
    assert_success(&report, "report with custom db");
    assert!(stdout(&report).contains("[rv musl] good: 通过"));
}

#[test]
fn no_import_skips_database_and_preserves_summary_and_evidence() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("skipped.db");
    let db_arg = db.display().to_string();
    let output = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "good",
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    assert!(out.contains("--no-import"), "{out}");
    assert!(out.contains("rv.log:"), "{out}");
    assert!(!out.contains("运行 ID："), "{out}");
    assert!(report_commands(&out).is_empty(), "{out}");
    assert!(!db.exists(), "--no-import wrote custom db");
    assert!(sqlite_files(&harness.xdg).is_empty());
    let campaign = campaign_path(&out);
    assert!(campaign.join("campaign.json").is_file());
    let attempts = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap();
    assert_eq!(attempts.len(), 1);
    assert!(attempts[0].path.join("manifest.json").is_file());
    assert!(attempts[0].path.join("rv.log").is_file());
    assert!(attempts[0].path.join("summary.json").is_file());
}

#[test]
fn import_failure_exits_nonzero_reports_stderr_and_keeps_summary() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("db-is-a-directory");
    fs::create_dir(&db).unwrap();
    let db_arg = db.display().to_string();
    let output = harness.xtest(
        &["--db", &db_arg, "run", "rv", "--libc", "musl", "good"],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    assert!(out.contains("索引导入失败"), "{out}");
    assert!(
        out.contains("结果：执行未完成、基础设施错误或证据异常（退出码 1）"),
        "{out}"
    );
    assert!(report_commands(&out).is_empty(), "{out}");
    assert!(err.contains("自动索引导入失败"), "{err}");
    assert!(err.contains("自动导入失败："), "{err}");
    assert!(err.contains(&db_arg), "{err}");
    assert!(err.contains("xtest --db"), "{err}");
    assert!(err.contains("import"), "{err}");
    let campaign = campaign_path(&out);
    let attempts = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap();
    assert_eq!(attempts.len(), 1);
    assert!(attempts[0].path.join("manifest.json").is_file());
    assert!(attempts[0].path.join("rv.log").is_file());

    let failure_db = harness._tmp.path().join("failure-db-directory");
    fs::create_dir(&failure_db).unwrap();
    let failure_db_arg = failure_db.display().to_string();
    let failed_test = harness.xtest(
        &[
            "--db",
            &failure_db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "bad",
        ],
        &[("FAKE_TFAIL_CASES", "bad")],
    );
    assert_eq!(
        failed_test.status.code(),
        Some(1),
        "import failure must dominate test-failure exit 2: stdout={}\nstderr={}",
        stdout(&failed_test),
        stderr(&failed_test)
    );
    assert!(
        stdout(&failed_test).contains("结果：执行未完成、基础设施错误或证据异常（退出码 1）"),
        "{}",
        stdout(&failed_test)
    );
}

#[test]
fn campaign_root_import_report_mixed_dirs_and_reimport_are_stable() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("campaign.sqlite3");
    let db_arg = db.display().to_string();
    let output = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "all",
            "--libc",
            "musl",
            "--no-import",
            "foo",
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let campaign = campaign_path(&stdout(&output));
    let attempts = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].number, 1);
    assert_eq!(attempts[1].number, 2);

    let before = harness.xtest(
        &["--db", &db_arg, "report", campaign.to_str().unwrap()],
        &[],
    );
    assert!(!before.status.success());
    let before_err = stderr(&before);
    assert!(before_err.contains("尚未导入"), "{before_err}");
    assert!(before_err.contains("import"), "{before_err}");

    let mixed = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "bar",
        ],
        &[],
    );
    assert_eq!(mixed.status.code(), Some(0));
    let plain_campaign = campaign_path(&stdout(&mixed));
    let plain = Campaign::open(&plain_campaign)
        .unwrap()
        .attempt_directories(&plain_campaign)
        .unwrap()
        .remove(0);

    let imported = harness.xtest(
        &[
            "--db",
            &db_arg,
            "import",
            campaign.to_str().unwrap(),
            plain.path.to_str().unwrap(),
        ],
        &[],
    );
    assert_success(&imported, "campaign and plain import");
    let import_out = stdout(&imported);
    let lines: Vec<_> = import_out.lines().collect();
    assert_eq!(lines.len(), 3, "{import_out}");
    let id1 = lines[0].split('\t').next().unwrap().to_owned();
    let id2 = lines[1].split('\t').next().unwrap().to_owned();
    assert_eq!(
        lines[0].split('\t').nth(1),
        Some(attempts[0].path.to_str().unwrap())
    );
    assert_eq!(
        lines[1].split('\t').nth(1),
        Some(attempts[1].path.to_str().unwrap())
    );
    assert_eq!(
        lines[2].split('\t').nth(1),
        Some(plain.path.to_str().unwrap())
    );
    assert_eq!(id1, attempts[0].run_id);
    assert_eq!(id2, attempts[1].run_id);

    let report = harness.xtest(
        &["--db", &db_arg, "report", campaign.to_str().unwrap()],
        &[],
    );
    assert_success(&report, "campaign report");
    let report_out = stdout(&report);
    let first = report_out.find(&format!("运行 {id1}")).unwrap();
    let second = report_out.find(&format!("运行 {id2}")).unwrap();
    assert!(first < second, "{report_out}");
    assert!(report_out.contains("[rv musl] foo: 通过"), "{report_out}");
    assert!(report_out.contains("[la musl] foo: 通过"), "{report_out}");
    let single1 = harness.xtest(&["--db", &db_arg, "report", &id1], &[]);
    let single2 = harness.xtest(&["--db", &db_arg, "report", &id2], &[]);
    assert_eq!(
        report_out,
        format!("{}{}", stdout(&single1), stdout(&single2)),
        "campaign report must match single reports in attempt order"
    );

    let report_json = harness.xtest(
        &[
            "--json",
            "--db",
            &db_arg,
            "report",
            campaign.to_str().unwrap(),
        ],
        &[],
    );
    assert_success(&report_json, "campaign report json");
    let value: Value = serde_json::from_slice(&report_json.stdout).unwrap();
    assert_eq!(value["schema_version"], json!(1));
    let data = &value["data"];
    assert_eq!(data["directory"], json!(campaign.display().to_string()));
    assert!(data["campaign_id"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(data["plan_id"].as_str().is_some_and(|s| !s.is_empty()));
    let runs = data["attempts"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0]["number"], json!(1));
    assert_eq!(runs[1]["number"], json!(2));
    assert_eq!(
        runs[0]["path"],
        json!(attempts[0].path.display().to_string())
    );
    assert_eq!(
        runs[1]["path"],
        json!(attempts[1].path.display().to_string())
    );
    assert_eq!(runs[0]["run"]["id"], json!(id1));
    assert_eq!(runs[1]["run"]["id"], json!(id2));
    assert_eq!(runs[0]["run"]["attempts"][0]["outcome"], json!("passing"));

    let reimport = harness.xtest(
        &["--db", &db_arg, "import", campaign.to_str().unwrap()],
        &[],
    );
    assert_success(&reimport, "reimport campaign");
    let reimport_ids: Vec<_> = stdout(&reimport)
        .lines()
        .map(|line| line.split('\t').next().unwrap().to_owned())
        .collect();
    assert_eq!(reimport_ids, [id1.clone(), id2.clone()]);
    let report_again = harness.xtest(
        &[
            "--json",
            "--db",
            &db_arg,
            "report",
            campaign.to_str().unwrap(),
        ],
        &[],
    );
    assert_success(&report_again, "report after reimport");
    let again: Value = serde_json::from_slice(&report_again.stdout).unwrap();
    assert_eq!(again["data"]["attempts"].as_array().unwrap().len(), 2);

    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    runtime.block_on(async {
        let mut store = Store::open(&db).await.unwrap();
        let runs = store.read(None, None).await.unwrap();
        assert_eq!(runs.len(), 3);
        for id in [&id1, &id2] {
            let stored = store.read(Some(id), None).await.unwrap();
            assert_eq!(stored.len(), 1);
            assert_eq!(stored[0].attempts.len(), 1);
        }
    });
}

#[test]
fn campaign_import_reports_each_failed_attempt_and_returns_nonzero() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("partial.sqlite3");
    let db_arg = db.display().to_string();
    let output = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "all",
            "--libc",
            "musl",
            "--no-import",
            "foo",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    let campaign = campaign_path(&stdout(&output));
    let attempts = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap();
    fs::write(attempts[1].path.join("manifest.json"), b"{not json").unwrap();

    let imported = harness.xtest(
        &["--db", &db_arg, "import", campaign.to_str().unwrap()],
        &[],
    );
    assert_eq!(imported.status.code(), Some(3));
    let import_out = stdout(&imported);
    let import_err = stderr(&imported);
    assert!(
        import_out.contains(attempts[0].run_id.as_str()),
        "{import_out}"
    );
    assert!(
        import_err.contains(attempts[1].path.to_str().unwrap()),
        "{import_err}"
    );
    assert!(
        !import_out.contains(attempts[1].run_id.as_str()),
        "{import_out}"
    );

    let first_report = harness.xtest(
        &["--db", &db_arg, "report", attempts[0].run_id.as_str()],
        &[],
    );
    assert_success(
        &first_report,
        "valid attempt was imported despite later failure",
    );
    let second_report = harness.xtest(
        &["--db", &db_arg, "report", attempts[1].run_id.as_str()],
        &[],
    );
    assert!(!second_report.status.success());
}

#[test]
fn run_imports_each_attempt_immediately_and_keeps_first_import_on_later_failure() {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };

    let harness = Harness::new();
    let db = harness._tmp.path().join("immediate.sqlite3");
    let db_arg = db.display().to_string();
    let calls = harness._tmp.path().join("immediate-calls.jsonl");
    let calls_arg = calls.display().to_string();
    let results = harness._tmp.path().join("immediate-results");
    let ready = harness._tmp.path().join("second-attempt-ready");
    let ready_arg = ready.display().to_string();
    let release = harness._tmp.path().join("second-attempt-release");
    let release_arg = release.display().to_string();
    let mut child = harness
        .command(
            &[
                "--db",
                &db_arg,
                "run",
                "all",
                "--libc",
                "musl",
                "--results-dir",
                results.to_str().unwrap(),
                "good",
            ],
            &[
                ("FAKE_CALL_LOG", calls_arg.as_str()),
                ("FAKE_BLOCK_ARCH", "la"),
                ("FAKE_BLOCK_READY", ready_arg.as_str()),
                ("FAKE_BLOCK_RELEASE", release_arg.as_str()),
                ("FAKE_LAUNCH_FAIL_ARCH", "la"),
            ],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready.exists() && Instant::now() < deadline {
        assert!(
            child.try_wait().unwrap().is_none(),
            "xtest exited before second attempt blocked"
        );
        thread::sleep(Duration::from_millis(20));
    }
    assert!(ready.exists(), "second attempt never started");

    let launches: Vec<Value> = fs::read_to_string(&calls)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(launches.len(), 2, "{launches:?}");
    assert_eq!(launches[0]["arch"], json!("rv"));
    assert_eq!(launches[1]["arch"], json!("la"));
    let first_id = launches[0]["run_id"].as_str().unwrap().to_owned();
    let second_id = launches[1]["run_id"].as_str().unwrap().to_owned();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    runtime.block_on(async {
        let mut store = Store::open(&db).await.unwrap();
        let runs = store.read(None, None).await.unwrap();
        assert_eq!(
            runs.len(),
            1,
            "first attempt must be imported before second finishes"
        );
        assert_eq!(runs[0].id, first_id);
        assert_eq!(runs[0].attempts[0].name, "good");
        assert_eq!(runs[0].attempts[0].outcome(), "passing");
        assert!(store.read(Some(&second_id), None).await.unwrap().is_empty());
    });

    fs::write(&release, b"go").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(out.contains("已导入："), "{out}");
    assert_eq!(out.matches("已导入：").count(), 1, "{out}");
    assert_eq!(output_ids(&out), vec![first_id.clone()], "{out}");
    assert_eq!(
        report_commands(&out),
        [format!("xtest --db {db_arg} report {first_id}")],
        "{out}"
    );
    assert!(out.contains("[rv musl] good: 通过"), "{out}");
    assert!(out.contains("rv.log:"), "{out}");
    assert!(
        out.contains("结果：执行未完成、基础设施错误或证据异常（退出码 1）"),
        "{out}"
    );
    assert!(err.contains("执行未完成（退出码 1）"), "{err}");
    assert!(err.contains("fake la launch failure"), "{err}");
    assert_eq!(launches.len(), 2);
    assert_ne!(first_id, second_id);

    let report = harness.run_output_command(&format!("xtest --db {db_arg} report {first_id}"));
    assert_success(&report, "report first immediate attempt");
    assert!(stdout(&report).contains("[rv musl] good: 通过"));
    let missing_second = harness.xtest(&["--db", &db_arg, "report", &second_id], &[]);
    assert!(!missing_second.status.success());
    runtime.block_on(async {
        let mut store = Store::open(&db).await.unwrap();
        let runs = store.read(None, None).await.unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].id, first_id);
    });
}

#[test]
fn corrupt_manifest_import_failure_continues_next_attempt_and_exits_infrastructure() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("corrupt-attempt.sqlite3");
    let db_arg = db.display().to_string();
    let calls = harness._tmp.path().join("corrupt-attempt-calls.jsonl");
    let results = harness._tmp.path().join("corrupt-attempt-results");
    let output = harness.xtest(
        &[
            "--json",
            "--db",
            &db_arg,
            "run",
            "all",
            "--libc",
            "musl",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[
            ("FAKE_CALL_LOG", calls.to_str().unwrap()),
            ("FAKE_CORRUPT_MANIFEST_ARCH", "rv"),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let launches: Vec<Value> = fs::read_to_string(&calls)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        launches.len(),
        2,
        "second attempt must still execute after first import failure"
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    let attempts = data["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    let first = &attempts[0];
    assert_eq!(first["arch"], json!("rv"));
    assert_eq!(first["outcome"], json!("incomplete"));
    assert_eq!(first["import"]["status"], json!("failed"));
    assert!(
        first["import"]["error"]
            .as_str()
            .is_some_and(|error| error.contains("证据无法解析") || error.contains("manifest")),
        "{first}"
    );
    assert_eq!(first["report_command"], json!(null));
    assert!(
        first["log"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_file()),
        "{first}"
    );
    let first_path = Path::new(first["path"].as_str().unwrap());
    assert_eq!(
        fs::read(first_path.join("manifest.json")).unwrap(),
        b"{not json"
    );
    assert!(first_path.join("rv.log").is_file());
    assert!(first_path.join("summary.json").is_file());

    let second = &attempts[1];
    let second_id = launches[1]["run_id"].as_str().unwrap();
    assert_eq!(second["arch"], json!("la"));
    assert_eq!(second["outcome"], json!("passing"));
    assert_eq!(second["import"]["status"], json!("imported"));
    assert_eq!(second["import"]["id"], json!(second_id));
    assert_eq!(
        second["report_command"],
        json!(format!("xtest --db {db_arg} report {second_id}"))
    );
    let cases = second["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 1);
    assert_eq!(cases[0]["name"], json!("good"));
    assert_eq!(cases[0]["outcome"], json!("passing"));
    assert!(
        second["log"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_file()),
        "{second}"
    );
    let report = harness.xtest(&["--db", &db_arg, "report", second_id], &[]);
    assert_success(&report, "later attempt imported despite earlier failure");
    assert!(stdout(&report).contains("[la musl] good: 通过"));
}

#[test]
fn database_import_failure_marks_each_attempt_and_continues_execution() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("db-is-a-directory-for-attempts");
    fs::create_dir(&db).unwrap();
    let db_arg = db.display().to_string();
    let calls = harness._tmp.path().join("db-failure-calls.jsonl");
    let results = harness._tmp.path().join("db-failure-results");
    let output = harness.xtest(
        &[
            "--json",
            "--db",
            &db_arg,
            "run",
            "all",
            "--libc",
            "musl",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[("FAKE_CALL_LOG", calls.to_str().unwrap())],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let launches: Vec<Value> = fs::read_to_string(&calls)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(launches.len(), 2);
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error == "自动索引导入失败")),
        "{data}"
    );
    let attempts = data["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    for (attempt, launch) in attempts.iter().zip(&launches) {
        assert_eq!(attempt["import"]["status"], json!("failed"), "{attempt}");
        assert!(
            attempt["import"]["error"]
                .as_str()
                .is_some_and(|error| error.contains(&db_arg)),
            "{attempt}"
        );
        assert_eq!(attempt["report_command"], json!(null));
        assert_eq!(attempt["outcome"], json!("passing"), "{attempt}");
        assert_eq!(attempt["complete"], json!(true), "{attempt}");
        assert_eq!(attempt["cases"][0]["name"], json!("good"), "{attempt}");
        assert_eq!(attempt["cases"][0]["outcome"], json!("passing"));
        assert_eq!(attempt["run_id"], launch["run_id"], "{attempt}");
        assert!(
            attempt["log"]
                .as_str()
                .is_some_and(|path| Path::new(path).is_file()),
            "{attempt}"
        );
    }
    let err = stderr(&output);
    assert!(err.contains("自动索引导入失败"), "{err}");
    assert!(err.contains("自动导入失败："), "{err}");
    assert_eq!(err.matches("自动导入失败：").count(), 2, "{err}");
}

#[test]
fn no_import_runs_both_attempts_without_database_or_import_lines() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("no-import-two.db");
    let db_arg = db.display().to_string();
    let calls = harness._tmp.path().join("no-import-two-calls.jsonl");
    let results = harness._tmp.path().join("no-import-two-results");
    let output = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "all",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[("FAKE_CALL_LOG", calls.to_str().unwrap())],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 2);
    assert!(!out.contains("已导入："), "{out}");
    assert!(output_ids(&out).is_empty(), "{out}");
    assert!(report_commands(&out).is_empty(), "{out}");
    assert!(out.contains("[rv musl] good: 通过"), "{out}");
    assert!(out.contains("[la musl] good: 通过"), "{out}");
    assert!(out.contains("--no-import"), "{out}");
    assert!(!db.exists(), "--no-import wrote custom db");
    assert!(sqlite_files(&harness.xdg).is_empty());
    let campaign = campaign_path(&out);
    let attempts = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap();
    assert_eq!(attempts.len(), 2);
    for attempt in attempts {
        assert!(attempt.path.join("manifest.json").is_file());
        assert!(attempt.path.join("summary.json").is_file());
    }
}

#[test]
fn report_single_evidence_directory_reads_originals_without_database() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("direct-report-results");
    let output = harness.xtest(
        &[
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
            "bad",
        ],
        &[("FAKE_TFAIL_CASES", "bad")],
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let campaign = campaign_path(&stdout(&output));
    let attempt = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap()
        .remove(0);
    let run_id = attempt.run_id.clone();
    assert!(sqlite_files(&harness.xdg).is_empty());

    let human = harness.xtest(&["report", attempt.path.to_str().unwrap()], &[]);
    assert_success(&human, "direct human report");
    let reported = stdout(&human);
    assert!(reported.contains(&format!("运行 {run_id}")), "{reported}");
    assert!(reported.contains("[rv musl] good: 通过"), "{reported}");
    assert!(reported.contains("[rv musl] bad: 失败"), "{reported}");
    assert!(reported.contains("TFAIL rv.log:"), "{reported}");
    assert!(sqlite_files(&harness.xdg).is_empty());

    let custom_db = harness
        ._tmp
        .path()
        .join("unused/nested/direct-report.sqlite3");
    let custom_db_arg = custom_db.display().to_string();
    let json = harness.xtest(
        &[
            "--json",
            "--db",
            &custom_db_arg,
            "report",
            attempt.path.to_str().unwrap(),
        ],
        &[],
    );
    assert_success(&json, "direct json report");
    let document = json_document(&json);
    let data = &document["data"];
    assert_eq!(data["id"], json!(run_id));
    assert_eq!(data["mode"], json!("runner"));
    assert_eq!(
        data["directory"],
        json!(attempt.path.canonicalize().unwrap().display().to_string())
    );
    let attempts = data["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0]["name"], json!("good"));
    assert_eq!(attempts[0]["outcome"], json!("passing"));
    assert_eq!(attempts[1]["name"], json!("bad"));
    assert_eq!(attempts[1]["outcome"], json!("failed"));
    assert_eq!(
        attempts[1]["assertions"]["TFAIL"].as_array().map(Vec::len),
        Some(1)
    );
    assert!(!custom_db.exists(), "direct report created custom db");
    assert!(
        !custom_db.parent().unwrap().exists(),
        "direct report created custom db directory"
    );
    assert!(sqlite_files(&harness.xdg).is_empty());
}

#[test]
fn results_dir_creates_canonicalizes_nested_root_and_auto_imports_report() {
    let harness = Harness::new();
    let real = harness._tmp.path().join("real-results");
    fs::create_dir_all(&real).unwrap();
    let alias = harness._tmp.path().join("alias-results");
    std::os::unix::fs::symlink(&real, &alias).unwrap();
    let requested = alias.join("missing/parent/results");
    let output = harness.xtest(
        &[
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            requested.to_str().unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    let err = stderr(&output);
    let expected_root = real.canonicalize().unwrap().join("missing/parent/results");
    assert!(expected_root.is_dir(), "results root was not created");
    let campaign = campaign_path(&out);
    assert_eq!(campaign.parent(), Some(expected_root.as_path()), "{out}");
    assert!(campaign.starts_with(&expected_root), "{out}");
    assert!(campaign.join("campaign.json").is_file());
    assert!(!out.contains(&alias.display().to_string()), "{out}");
    assert!(out.contains(&expected_root.display().to_string()), "{out}");
    let attempts = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap();
    assert_eq!(attempts.len(), 1);
    assert!(attempts[0].path.starts_with(&expected_root));
    assert!(attempts[0].path.join("manifest.json").is_file());

    assert!(
        err.contains("[rv musl] 第 1/1 组：开始执行 1 个用例"),
        "{err}"
    );
    assert!(
        err.contains("[rv musl] 第 1/1 组：执行完成（退出码 0）"),
        "{err}"
    );
    assert!(err.contains("耗时 "), "{err}");
    assert!(!out.contains("第 1/1 组"), "{out}");
    assert!(!out.contains("开始执行"), "{out}");
    assert!(!out.contains("耗时"), "{out}");

    let ids = output_ids(&out);
    assert_eq!(ids.len(), 1, "{out}");
    let commands = report_commands(&out);
    assert_eq!(commands, [format!("xtest report {}", ids[0])], "{out}");
    let report = harness.run_output_command(&commands[0]);
    assert_success(&report, "report custom results-dir run");
    let reported = stdout(&report);
    assert!(
        reported.contains(&expected_root.display().to_string()),
        "{reported}"
    );
    let campaign_report = harness.xtest(&["report", campaign.to_str().unwrap()], &[]);
    assert_success(&campaign_report, "report custom campaign directory");
    assert!(
        stdout(&campaign_report).contains(&expected_root.display().to_string()),
        "{}",
        stdout(&campaign_report)
    );
}

#[test]
fn full_results_dir_uses_full_progress_label_and_custom_root() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("full-results");
    let output = harness.xtest(
        &["full", "rv", "--results-dir", results.to_str().unwrap()],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    let err = stderr(&output);
    let campaign = campaign_path(&out);
    assert_eq!(
        campaign.parent(),
        Some(results.canonicalize().unwrap().as_path())
    );
    assert!(
        err.contains("[rv full] 第 1/1 组：开始执行 4 个用例"),
        "{err}"
    );
    assert!(
        err.contains("[rv full] 第 1/1 组：执行完成（退出码 0）"),
        "{err}"
    );
    assert!(!out.contains("[rv full] 第 1/1 组"), "{out}");
    assert!(!out.contains("耗时"), "{out}");
    assert_eq!(output_ids(&out).len(), 1, "{out}");
}

#[test]
fn results_dir_rejects_existing_file_and_child_before_campaign_or_import() {
    let harness = Harness::new();
    let file = harness._tmp.path().join("results-is-file");
    fs::write(&file, b"not a directory").unwrap();
    for (index, requested) in [file.clone(), file.join("child")].into_iter().enumerate() {
        let db = harness
            ._tmp
            .path()
            .join(format!("invalid-results-{index}.sqlite3"));
        let db_arg = db.display().to_string();
        let output = harness.xtest(
            &[
                "--db",
                &db_arg,
                "run",
                "rv",
                "--libc",
                "musl",
                "--results-dir",
                requested.to_str().unwrap(),
                "good",
            ],
            &[],
        );
        assert_eq!(
            output.status.code(),
            Some(1),
            "stdout={}\nstderr={}",
            stdout(&output),
            stderr(&output)
        );
        let out = stdout(&output);
        let err = stderr(&output);
        assert!(!out.contains("Campaign:"), "{out}");
        assert!(err.contains("结果根目录"), "{err}");
        assert!(err.contains(&requested.display().to_string()), "{err}");
        assert!(!db.exists(), "invalid results dir must fail before import");
    }
}

#[test]
fn quiet_suppresses_progress_without_hiding_summary_or_error_diagnostics() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("quiet-results");
    let output = harness.xtest(
        &[
            "run",
            "rv",
            "--libc",
            "musl",
            "--quiet",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(out.contains("Campaign:"), "{out}");
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    assert_eq!(output_ids(&out).len(), 1, "{out}");
    assert!(!err.contains("第 1/1 组"), "{err}");
    assert!(!err.contains("开始执行"), "{err}");
    assert!(!err.contains("执行完成"), "{err}");
    assert!(!err.contains("耗时"), "{err}");

    let db = harness._tmp.path().join("quiet-db-is-directory");
    fs::create_dir(&db).unwrap();
    let db_arg = db.display().to_string();
    let failed = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--quiet",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(failed.status.code(), Some(1));
    let out = stdout(&failed);
    let err = stderr(&failed);
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    assert!(out.contains("索引导入失败"), "{out}");
    assert!(
        out.contains("结果：执行未完成、基础设施错误或证据异常（退出码 1）"),
        "{out}"
    );
    assert!(err.contains("自动索引导入失败"), "{err}");
    assert!(err.contains("自动导入失败："), "{err}");
    assert!(!err.contains("第 1/1 组"), "{err}");
    assert!(!err.contains("开始执行"), "{err}");
    assert!(!err.contains("耗时"), "{err}");
}

#[test]
fn report_rejects_missing_ids_and_invalid_directories() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("errors.sqlite3");
    let db_arg = db.display().to_string();
    let missing = harness.xtest(&["--db", &db_arg, "report", "does-not-exist"], &[]);
    assert!(!missing.status.success());
    assert!(
        stderr(&missing).contains("找不到该运行标识"),
        "{}",
        stderr(&missing)
    );

    let not_campaign = harness._tmp.path().join("not-campaign");
    fs::create_dir_all(&not_campaign).unwrap();
    let invalid = harness.xtest(
        &["--db", &db_arg, "report", not_campaign.to_str().unwrap()],
        &[],
    );
    assert!(!invalid.status.success());
    assert!(
        stderr(&invalid).contains("不是 Campaign 根目录"),
        "{}",
        stderr(&invalid)
    );

    fs::write(not_campaign.join("campaign.json"), b"{bad").unwrap();
    let malformed = harness.xtest(
        &["--db", &db_arg, "report", not_campaign.to_str().unwrap()],
        &[],
    );
    assert!(!malformed.status.success());
    assert!(
        stderr(&malformed).contains("无效的 Campaign 目录"),
        "{}",
        stderr(&malformed)
    );

    let corrupt_evidence = harness._tmp.path().join("corrupt-evidence");
    fs::create_dir(&corrupt_evidence).unwrap();
    fs::write(corrupt_evidence.join("manifest.json"), b"{bad").unwrap();
    let unused_db = harness._tmp.path().join("unused-corrupt-evidence.sqlite3");
    let unused_db_arg = unused_db.display().to_string();
    let corrupt = harness.xtest(
        &[
            "--db",
            &unused_db_arg,
            "report",
            corrupt_evidence.to_str().unwrap(),
        ],
        &[],
    );
    assert!(!corrupt.status.success());
    let corrupt_err = stderr(&corrupt);
    assert!(corrupt_err.contains("无效的证据目录"), "{corrupt_err}");
    assert!(corrupt_err.contains("manifest.json"), "{corrupt_err}");
    assert!(!unused_db.exists());

    let missing_path = harness._tmp.path().join("missing-evidence-dir");
    let missing_db = harness._tmp.path().join("unused-missing-evidence.sqlite3");
    let missing_db_arg = missing_db.display().to_string();
    let missing = harness.xtest(
        &[
            "--db",
            &missing_db_arg,
            "report",
            missing_path.to_str().unwrap(),
        ],
        &[],
    );
    assert!(!missing.status.success());
    let missing_err = stderr(&missing);
    assert!(missing_err.contains("证据目录不存在"), "{missing_err}");
    assert!(missing_err.contains(&missing_path.display().to_string()));
    assert!(!missing_db.exists());

    let evidence_file = harness._tmp.path().join("evidence-is-file");
    fs::write(&evidence_file, b"not a directory").unwrap();
    let file_db = harness._tmp.path().join("unused-evidence-file.sqlite3");
    let file_db_arg = file_db.display().to_string();
    let file = harness.xtest(
        &[
            "--db",
            &file_db_arg,
            "report",
            evidence_file.to_str().unwrap(),
        ],
        &[],
    );
    assert!(!file.status.success());
    let file_err = stderr(&file);
    assert!(file_err.contains("不是证据目录"), "{file_err}");
    assert!(!file_db.exists());
}

#[test]
fn json_run_success_tconf_and_tfail_emit_pure_documents_and_exit_codes() {
    let harness = Harness::new();
    let success = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            harness
                ._tmp
                .path()
                .join("success-results")
                .to_str()
                .unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(
        success.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&success),
        stderr(&success)
    );
    let document = json_document(&success);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    assert_eq!(data["mode"], json!("runner"));
    assert_eq!(data["errors"], json!([]));
    assert!(
        data["campaign"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_dir())
    );
    assert!(data["campaign_id"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(data["plan_id"].as_str().is_some_and(|s| !s.is_empty()));
    let attempts = data["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 1);
    let attempt = &attempts[0];
    assert_eq!(attempt["number"], json!(1));
    assert_eq!(attempt["arch"], json!("rv"));
    assert_eq!(attempt["libc"], json!("musl"));
    assert_eq!(attempt["libcs"], json!(["musl"]));
    assert_eq!(attempt["mode"], json!("runner"));
    assert_eq!(attempt["complete"], json!(true));
    assert_eq!(attempt["errors"], json!([]));
    assert!(
        attempt["path"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_dir())
    );
    assert!(
        attempt["process_log"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_file())
    );
    assert_eq!(attempt["import"]["status"], json!("imported"));
    assert_eq!(attempt["import"]["error"], json!(null));
    let id = attempt["import"]["id"].as_str().unwrap();
    assert_eq!(attempt["run_id"], json!(id));
    assert_eq!(
        attempt["report_command"],
        json!(format!("xtest report {id}"))
    );
    let cases = attempt["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 1);
    assert_eq!(cases[0]["name"], json!("good"));
    assert_eq!(cases[0]["arch"], json!("rv"));
    assert_eq!(cases[0]["libc"], json!("musl"));
    assert_eq!(cases[0]["ordinal"], json!(1));
    assert_eq!(cases[0]["outcome"], json!("passing"));
    assert_eq!(cases[0]["exit"], json!(0));
    assert_eq!(
        cases[0]["assertions"],
        json!({"TPASS": 1, "TFAIL": 0, "TBROK": 0, "TCONF": 0, "TWARN": 0})
    );
    assert_eq!(cases[0]["log"], json!("rv.log"));
    assert!(cases[0]["start"].as_u64().is_some());
    assert!(cases[0]["end"].as_u64().is_some());
    assert_eq!(cases[0]["failures"], json!([]));
    assert_eq!(cases[0]["errors"], json!([]));
    let err = stderr(&success);
    assert!(
        err.contains("[rv musl] 第 1/1 组：开始执行 1 个用例"),
        "{err}"
    );
    assert!(
        err.contains("[rv musl] 第 1/1 组：执行完成（退出码 0）"),
        "{err}"
    );
    let report = harness.run_output_command(attempt["report_command"].as_str().unwrap());
    assert_success(&report, "report from json command");
    assert!(stdout(&report).contains(&format!("运行 {id}")));

    let skipped = harness.xtest(
        &[
            "run",
            "rv",
            "--json",
            "--libc",
            "musl",
            "--results-dir",
            harness._tmp.path().join("skip-results").to_str().unwrap(),
            "pass",
            "skip",
        ],
        &[("FAKE_TCONF_CASES", "skip")],
    );
    assert_eq!(
        skipped.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&skipped),
        stderr(&skipped)
    );
    let document = json_document(&skipped);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    let cases = data["attempts"][0]["cases"].as_array().unwrap();
    assert_eq!(cases[0]["outcome"], json!("passing"));
    assert_eq!(cases[1]["outcome"], json!("skipped"));
    assert_eq!(cases[1]["exit"], json!(32));
    assert_eq!(cases[1]["assertions"]["TCONF"], json!(1));
    assert_eq!(cases[1]["failures"], json!([]));

    let failed = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            harness._tmp.path().join("fail-results").to_str().unwrap(),
            "good",
            "bad",
        ],
        &[("FAKE_TFAIL_CASES", "bad")],
    );
    assert_eq!(
        failed.status.code(),
        Some(2),
        "stdout={}\nstderr={}",
        stdout(&failed),
        stderr(&failed)
    );
    let document = json_document(&failed);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(2));
    assert_eq!(data["exit_class"], json!("test_failure"));
    assert_eq!(data["errors"], json!([]));
    let attempt = &data["attempts"][0];
    assert_eq!(attempt["complete"], json!(true));
    let cases = attempt["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 2);
    assert_eq!(cases[0]["name"], json!("good"));
    assert_eq!(cases[0]["outcome"], json!("passing"));
    assert_eq!(cases[1]["name"], json!("bad"));
    assert_eq!(cases[1]["outcome"], json!("failed"));
    assert_eq!(cases[1]["exit"], json!(33));
    assert_eq!(
        cases[1]["assertions"],
        json!({"TPASS": 0, "TFAIL": 1, "TBROK": 0, "TCONF": 0, "TWARN": 0})
    );
    let raw =
        fs::read_to_string(Path::new(attempt["path"].as_str().unwrap()).join("rv.log")).unwrap();
    let line = raw
        .lines()
        .position(|line| line.contains("TFAIL"))
        .map(|index| index + 1)
        .expect("TFAIL line");
    let failures = cases[1]["failures"].as_array().unwrap();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0]["kind"], json!("TFAIL"));
    assert_eq!(failures[0]["log"], json!("rv.log"));
    assert_eq!(failures[0]["line"], json!(line));
    assert_eq!(failures[0]["text"], json!("bad.c:42: TFAIL: bad failed"));
    assert_eq!(failures[0]["error"], json!(null));
    let err = stderr(&failed);
    assert!(
        err.contains("[rv musl] 第 1/1 组：开始执行 2 个用例"),
        "{err}"
    );
    assert!(
        err.contains("[rv musl] 第 1/1 组：执行完成（退出码 0）"),
        "{err}"
    );
    let command = attempt["report_command"].as_str().unwrap();
    let report = harness.run_output_command(command);
    assert_success(&report, "report failed json run");
    assert!(stdout(&report).contains("TFAIL rv.log:"));
}

#[test]
fn json_run_no_import_custom_db_full_and_results_dir() {
    let harness = Harness::new();
    let custom_db = harness._tmp.path().join("json-custom.sqlite3");
    let custom_db_arg = custom_db.display().to_string();
    let output = harness.xtest(
        &[
            "--json",
            "--db",
            &custom_db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            harness._tmp.path().join("custom-results").to_str().unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let document = json_document(&output);
    let attempt = &document["data"]["attempts"][0];
    let id = attempt["run_id"].as_str().unwrap();
    assert_eq!(attempt["import"]["status"], json!("imported"));
    assert_eq!(
        attempt["report_command"],
        json!(format!("xtest --db {custom_db_arg} report {id}"))
    );
    assert!(custom_db.is_file());
    let report = harness.run_output_command(attempt["report_command"].as_str().unwrap());
    assert_success(&report, "report command with custom db from json");

    let skipped_db = harness._tmp.path().join("skipped-json.db");
    let skipped_db_arg = skipped_db.display().to_string();
    let no_import = harness.xtest(
        &[
            "--json",
            "--db",
            &skipped_db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            harness
                ._tmp
                .path()
                .join("no-import-results")
                .to_str()
                .unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(no_import.status.code(), Some(0), "{}", stderr(&no_import));
    let document = json_document(&no_import);
    let attempt = &document["data"]["attempts"][0];
    assert_eq!(attempt["import"]["status"], json!("not_imported"));
    assert_eq!(attempt["import"]["id"], json!(null));
    assert_eq!(attempt["import"]["error"], json!(null));
    assert_eq!(attempt["report_command"], json!(null));
    assert!(!skipped_db.exists());
    assert!(
        Path::new(attempt["path"].as_str().unwrap())
            .join("manifest.json")
            .is_file()
    );
    assert!(
        Path::new(attempt["path"].as_str().unwrap())
            .join("rv.log")
            .is_file()
    );

    let full_results = harness._tmp.path().join("full-json-results");
    let full = harness.xtest(
        &[
            "--json",
            "full",
            "rv",
            "--results-dir",
            full_results.to_str().unwrap(),
        ],
        &[],
    );
    assert_eq!(full.status.code(), Some(0), "{}", stderr(&full));
    let document = json_document(&full);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("full"));
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    let attempt = &data["attempts"][0];
    assert_eq!(attempt["arch"], json!("rv"));
    assert_eq!(attempt["libc"], json!(null));
    assert_eq!(attempt["libcs"], json!(["musl", "glibc"]));
    assert_eq!(attempt["mode"], json!("full"));
    assert_eq!(attempt["complete"], json!(true));
    assert_eq!(attempt["import"]["status"], json!("imported"));
    let cases = attempt["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 4);
    assert_eq!(
        cases
            .iter()
            .map(|case| (
                case["libc"].as_str().unwrap(),
                case["name"].as_str().unwrap()
            ))
            .collect::<Vec<_>>(),
        [
            ("musl", "m1"),
            ("musl", "m2"),
            ("glibc", "g1"),
            ("glibc", "g2")
        ]
    );
    let expected_root = full_results.canonicalize().unwrap();
    let campaign = Path::new(data["campaign"].as_str().unwrap());
    assert_eq!(campaign.parent(), Some(expected_root.as_path()));
    assert!(Path::new(attempt["path"].as_str().unwrap()).starts_with(&expected_root));
    let err = stderr(&full);
    assert!(
        err.contains("[rv full] 第 1/1 组：开始执行 4 个用例"),
        "{err}"
    );
    assert!(
        err.contains("[rv full] 第 1/1 组：执行完成（退出码 0）"),
        "{err}"
    );
}

#[test]
fn json_run_quiet_and_verbose_keep_stdout_clean_and_stderr_diagnostics() {
    let harness = Harness::new();
    let verbose = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--verbose",
            "--results-dir",
            harness
                ._tmp
                .path()
                .join("json-verbose-results")
                .to_str()
                .unwrap(),
            "good",
        ],
        &[("FAKE_PROCESS_OUTPUT", "json-token-verbose")],
    );
    assert_eq!(verbose.status.code(), Some(0), "{}", stderr(&verbose));
    let document = json_document(&verbose);
    let raw_stdout = stdout(&verbose);
    assert!(!raw_stdout.contains("json-token-verbose"), "{raw_stdout}");
    let err = stderr(&verbose);
    assert!(err.contains("launcher-stdout:json-token-verbose"), "{err}");
    assert!(err.contains("launcher-stderr:json-token-verbose"), "{err}");
    assert!(
        err.contains("[rv musl] 第 1/1 组：开始执行 1 个用例"),
        "{err}"
    );
    let path = Path::new(document["data"]["attempts"][0]["path"].as_str().unwrap());
    let process_log = fs::read_to_string(path.join("process.log")).unwrap();
    assert!(process_log.contains("launcher-stdout:json-token-verbose"));
    assert!(process_log.contains("launcher-stderr:json-token-verbose"));

    let quiet = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--quiet",
            "--verbose",
            "--results-dir",
            harness
                ._tmp
                .path()
                .join("json-quiet-results")
                .to_str()
                .unwrap(),
            "good",
        ],
        &[("FAKE_PROCESS_OUTPUT", "json-token-quiet")],
    );
    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    json_document(&quiet);
    let err = stderr(&quiet);
    assert!(err.contains("launcher-stdout:json-token-quiet"), "{err}");
    assert!(err.contains("launcher-stderr:json-token-quiet"), "{err}");
    for forbidden in ["第 1/1 组", "开始执行", "耗时 "] {
        assert!(!err.contains(forbidden), "{forbidden}: {err}");
    }
    assert!(!stdout(&quiet).contains("json-token-quiet"));
}

#[test]
fn json_run_infrastructure_missing_evidence_and_import_failure_still_emit_json() {
    let harness = Harness::new();
    let corrupt = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            harness._tmp.path().join("corrupt-json").to_str().unwrap(),
            "good",
        ],
        &[("FAKE_CORRUPT_MANIFEST", "1")],
    );
    assert_eq!(
        corrupt.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&corrupt),
        stderr(&corrupt)
    );
    let document = json_document(&corrupt);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|e| e.as_str().is_some_and(|s| s.contains("证据无法解析")))),
        "{data}"
    );
    let attempt = &data["attempts"][0];
    assert_eq!(attempt["complete"], json!(null));
    assert_eq!(attempt["outcome"], json!("incomplete"));
    assert!(
        attempt["path"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_dir())
    );
    assert!(
        attempt["log"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_file()),
        "{attempt}"
    );
    assert!(
        attempt["process_log"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_file()),
        "{attempt}"
    );
    assert!(
        attempt["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|e| e.as_str().is_some_and(|s| s.contains("证据无法解析")))),
        "{attempt}"
    );
    assert_eq!(attempt["import"]["status"], json!("failed"));
    assert!(
        attempt["import"]["error"]
            .as_str()
            .is_some_and(|e| !e.is_empty())
    );
    assert_eq!(attempt["report_command"], json!(null));
    assert_eq!(attempt["cases"], json!([]));
    let err = stderr(&corrupt);
    assert!(err.contains("执行未完成（退出码 1）"), "{err}");
    assert!(err.contains("运行证据无法解析"), "{err}");
    assert!(err.contains("过程日志："), "{err}");

    let directory_db = harness._tmp.path().join("json-db-directory");
    fs::create_dir(&directory_db).unwrap();
    let directory_db_arg = directory_db.display().to_string();
    let import_failed = harness.xtest(
        &[
            "--json",
            "--db",
            &directory_db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            harness
                ._tmp
                .path()
                .join("import-fail-json")
                .to_str()
                .unwrap(),
            "good",
            "bad",
        ],
        &[("FAKE_TFAIL_CASES", "bad")],
    );
    assert_eq!(
        import_failed.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&import_failed),
        stderr(&import_failed)
    );
    let document = json_document(&import_failed);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|e| e.as_str() == Some("自动索引导入失败"))),
        "{data}"
    );
    let attempt = &data["attempts"][0];
    assert_eq!(attempt["import"]["status"], json!("failed"));
    assert!(
        attempt["import"]["error"]
            .as_str()
            .is_some_and(|e| !e.is_empty())
    );
    assert_eq!(attempt["report_command"], json!(null));
    assert!(
        attempt["path"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_dir())
    );
    let cases = attempt["cases"].as_array().unwrap();
    assert_eq!(cases[1]["name"], json!("bad"));
    assert_eq!(cases[1]["outcome"], json!("failed"));
    assert_eq!(cases[1]["failures"][0]["kind"], json!("TFAIL"));
    let err = stderr(&import_failed);
    assert!(err.contains("自动索引导入失败"), "{err}");
    assert!(err.contains("自动导入失败："), "{err}");
    assert!(err.contains(&directory_db_arg), "{err}");
    assert!(err.contains("xtest --db"), "{err}");
    assert!(err.contains("import"), "{err}");
}

#[test]
fn json_run_launch_failure_keeps_attempt_location_and_outcome() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("launch-fail-results");
    let output = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[("FAKE_LAUNCH_FAIL", "3")],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    let attempt = &data["attempts"][0];
    assert_eq!(attempt["complete"], json!(null));
    assert_eq!(attempt["outcome"], json!("incomplete"));
    assert_eq!(attempt["cases"], json!([]));
    assert!(
        attempt["process_log"]
            .as_str()
            .is_some_and(|p| Path::new(p).is_file()),
        "{attempt}"
    );
    assert!(
        attempt["log"].is_null() || attempt["log"].as_str().is_some(),
        "{attempt}"
    );
    assert!(
        attempt["errors"]
            .as_array()
            .is_some_and(|errors| !errors.is_empty()),
        "{attempt}"
    );
}

#[test]
fn json_run_cancellation_reports_cancelled_exit_class() {
    let harness = Harness::new();
    let results = harness._tmp.path().join("cancel-run-results");
    let output = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
        ],
        &[("FAKE_PLAN_SIGNAL", "SIGTERM")],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("runner"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("cancelled"));
    assert_eq!(data["attempts"], json!([]));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("执行被中断")))),
        "{data}"
    );
}

#[test]
fn json_probe_cancellation_reports_cancelled_exit_class() {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };

    let harness = Harness::new();
    let ready = harness._tmp.path().join("probe-cancel-ready");
    let ready_arg = ready.display().to_string();
    let mut command = harness.command(
        &["--json", "probe", "rv", "probe.c"],
        &[
            ("FAKE_PROBE_CANCEL", "1"),
            ("FAKE_READY", ready_arg.as_str()),
        ],
    );
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready.exists() && Instant::now() < deadline {
        assert!(
            child.try_wait().unwrap().is_none(),
            "probe exited before reaching ready state"
        );
        thread::sleep(Duration::from_millis(20));
    }
    assert!(ready.exists(), "fake probe did not reach ready state");
    let killed = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success(), "failed to signal xtest child");
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(143),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("probe"));
    assert_eq!(data["exit_code"], json!(143));
    assert_eq!(data["exit_class"], json!("cancelled"));
    let target = &data["targets"][0];
    assert_eq!(target["arch"], json!("rv"));
    assert_eq!(target["libc"], json!("musl"));
    assert_eq!(target["exit_code"], json!(143));
    assert_eq!(target["exit_class"], json!("cancelled"));
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("执行被中断")))),
        "{target}"
    );
}

#[test]
fn json_run_schedule_error_and_recover_preserve_contract() {
    let harness = Harness::new();
    let not_dir = harness._tmp.path().join("json-results-file");
    fs::write(&not_dir, b"file").unwrap();
    let invalid = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            not_dir.to_str().unwrap(),
            "good",
        ],
        &[],
    );
    assert_eq!(invalid.status.code(), Some(1));
    let document = json_document(&invalid);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert_eq!(data["mode"], json!("runner"));
    assert_eq!(data["campaign"], json!(null));
    assert_eq!(data["attempts"], json!([]));
    assert!(
        data["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|e| e.as_str().is_some_and(|s| s.contains("结果根目录")))),
        "{data}"
    );
    assert!(stderr(&invalid).contains("结果根目录"));

    let results = harness._tmp.path().join("recover-results");
    let first = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
            "later",
        ],
        &[("FAKE_STOP_AFTER", "1")],
    );
    assert_eq!(first.status.code(), Some(1), "{}", stderr(&first));
    let first_document = json_document(&first);
    let first_data = &first_document["data"];
    assert_eq!(first_data["exit_code"], json!(1));
    assert_eq!(first_data["exit_class"], json!("infrastructure_failure"));
    let campaign = first_data["campaign"].as_str().unwrap().to_owned();
    let campaign_id = first_data["campaign_id"].as_str().unwrap().to_owned();
    let plan_id = first_data["plan_id"].as_str().unwrap().to_owned();
    let first_attempt = &first_data["attempts"][0];
    let first_run_id = first_attempt["run_id"].as_str().unwrap().to_owned();
    assert_eq!(first_attempt["number"], json!(1));
    assert_eq!(first_attempt["cases"][0]["outcome"], json!("passing"));
    assert_eq!(first_attempt["cases"][1]["outcome"], json!("not_run"));
    assert_eq!(first_attempt["import"]["status"], json!("not_imported"));

    let recovered = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "--recover",
            &campaign,
            "good",
            "later",
        ],
        &[],
    );
    assert_eq!(
        recovered.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&recovered),
        stderr(&recovered)
    );
    let document = json_document(&recovered);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    assert_eq!(data["campaign"], json!(campaign));
    assert_eq!(data["campaign_id"], json!(campaign_id));
    assert_eq!(data["plan_id"], json!(plan_id));
    let attempts = data["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0]["number"], json!(2));
    assert_ne!(attempts[0]["run_id"], json!(first_run_id));
    assert_eq!(attempts[0]["complete"], json!(true));
    assert_eq!(attempts[0]["cases"][0]["name"], json!("later"));
    assert_eq!(attempts[0]["cases"][0]["outcome"], json!("passing"));
    assert_eq!(attempts[0]["import"]["status"], json!("not_imported"));
    let campaign_state = Campaign::open(Path::new(&campaign)).unwrap();
    let attempts = campaign_state
        .attempt_directories(Path::new(&campaign))
        .unwrap();
    assert_eq!(attempts.len(), 2);
    let entries: Vec<_> = fs::read_dir(&results)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries, [PathBuf::from(&campaign)]);
}

#[test]
fn json_probe_custom_all_targets_emit_compilation_and_status_fields() {
    let harness = Harness::new();
    let output = harness.xtest(
        &["--json", "probe", "all", "probe.c", "--libc", "all"],
        &[("FAKE_PROCESS_OUTPUT", "probe-custom-noise")],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("probe"));
    assert_eq!(data["source"], json!("probe.c"));
    assert_eq!(data["guest"], json!(false));
    assert_eq!(data["cflags"], json!([]));
    assert_eq!(data["builtin"], json!(null));
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["exit_class"], json!("success"));
    assert_eq!(data["errors"], json!([]));
    let targets = data["targets"].as_array().unwrap();
    assert_eq!(
        targets
            .iter()
            .map(|target| (
                target["arch"].as_str().unwrap(),
                target["libc"].as_str().unwrap()
            ))
            .collect::<Vec<_>>(),
        [
            ("rv", "musl"),
            ("rv", "glibc"),
            ("la", "musl"),
            ("la", "glibc")
        ]
    );
    for target in targets {
        assert_eq!(target["source"], json!("probe.c"));
        assert_eq!(target["guest"], json!(false));
        assert_eq!(target["builtin"], json!(null));
        assert_eq!(target["kind"], json!("custom"));
        assert_eq!(target["cflags"], json!([]));
        assert_eq!(target["exit_code"], json!(0));
        assert_eq!(target["exit_class"], json!("success"));
        assert_eq!(target["errors"], json!([]));
        let evidence = Path::new(target["evidence"].as_str().unwrap());
        assert!(evidence.is_dir(), "{target}");
        let run_id = target["run_id"].as_str().expect("probe run id");
        assert_eq!(run_id.len(), 32);
        let compile = &target["compile"];
        assert_eq!(compile["exit"], json!(0));
        assert_eq!(compile["binary_sha256"], json!("c".repeat(64)));
        assert!(
            compile["command"]
                .as_array()
                .is_some_and(|command| command.iter().any(|arg| arg.as_str() == Some("probe.c")))
        );
        assert!(compile.get("error").is_none_or(Value::is_null));
        assert_eq!(target["manifest"]["launch_check"], json!("passed"));
        assert_eq!(target["manifest"]["environment"]["SNAPSHOT"], json!("y"));
        assert!(
            target["manifest"]["qemu_command"]
                .as_array()
                .is_some_and(|args| args.contains(&json!("-snapshot")))
        );
        assert_eq!(target["summary"]["complete"], json!(true));
        assert_eq!(target["summary"]["host_exit"], json!(0));
        assert_eq!(target["summary"]["guest_status"], json!([0]));
        assert_eq!(target["summary"]["errors"], json!([]));
        assert_eq!(target["status"]["complete"], json!(true));
        assert_eq!(target["status"]["host_exit"], json!(0));
        assert_eq!(target["status"]["guest_status"], json!([0]));
        assert_eq!(target["status"]["launch_check"], json!("passed"));
        assert_eq!(target["status"]["snapshot"], json!("y"));
        assert_eq!(target["status"]["qemu_snapshot"], json!(true));
        assert_eq!(target["assertions"]["status"], json!("not_applicable"));
        assert_eq!(target["assertions"]["kind"], json!("custom"));
        assert_eq!(target["assertions"]["errors"], json!([]));
        assert!(target["assertions"].get("TPASS").is_none());
        assert!(target["assertions"].get("TFAIL").is_none());
        assert!(
            target["log"]
                .as_str()
                .is_some_and(|path| Path::new(path).is_file())
        );
        assert!(
            target["compile_log"]
                .as_str()
                .is_some_and(|path| Path::new(path).is_file())
        );
    }
    let raw_stdout = stdout(&output);
    assert!(!raw_stdout.contains("probe-custom-noise"), "{raw_stdout}");
    let err = stderr(&output);
    assert!(err.contains("证据目录："), "{err}");
    assert!(!err.contains("launcher-stdout:probe-custom-noise"), "{err}");
    assert!(!err.contains("launcher-stderr:probe-custom-noise"), "{err}");
    for target in targets {
        let process_log = Path::new(target["process_log"].as_str().unwrap());
        let text = fs::read_to_string(process_log).unwrap();
        assert!(
            text.contains("launcher-stdout:probe-custom-noise"),
            "{text}"
        );
        assert!(
            text.contains("launcher-stderr:probe-custom-noise"),
            "{text}"
        );
    }
}

#[test]
fn non_json_custom_and_guest_probes_keep_legacy_behavior_without_evidence_fields() {
    let harness = Harness::new();
    for args in [
        vec!["probe", "rv", "probe.c"],
        vec!["probe", "rv", "--guest", "probe.c"],
    ] {
        let output = harness.xtest(&args, &[("FAKE_PROBE_LEGACY", "1")]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "args={args:?} stdout={}\nstderr={}",
            stdout(&output),
            stderr(&output)
        );
    }
    let compile_failure = harness.xtest(
        &["probe", "rv", "probe.c"],
        &[("FAKE_PROBE_COMPILE_FAIL", "1")],
    );
    assert_eq!(
        compile_failure.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&compile_failure),
        stderr(&compile_failure)
    );

    let json = harness.xtest(
        &["--json", "probe", "rv", "probe.c"],
        &[("FAKE_PROBE_LEGACY", "1")],
    );
    assert_eq!(
        json.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&json),
        stderr(&json)
    );
    let document = json_document(&json);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert!(
        data["targets"][0]["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| error
                .as_str()
                .is_some_and(|text| { text.contains("missing manifest.json") }))),
        "{data}"
    );

    let builtin = harness.xtest(
        &[
            "probe",
            "rv",
            "tests/probes/pipe-atomicity.c",
            "--libc",
            "musl",
        ],
        &[("FAKE_PROBE_LEGACY", "1")],
    );
    assert_eq!(
        builtin.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&builtin),
        stderr(&builtin)
    );
}

#[test]
fn json_probe_builtin_assertions_and_unix_pass_are_structured() {
    let harness = Harness::new();
    let pipe_lines = "\
PIPE_ATOMICITY_PASS case=blocking_two_writer_atomicity
PIPE_ATOMICITY_PASS case=nonblocking_insufficient_space_eagain_no_partial
PIPE_ATOMICITY_PASS case=nonblocking_sufficient_space_full_write
PIPE_ATOMICITY_PASS case=resize_wakes_blocked_writer
PIPE_ATOMICITY_PASS case=closed_reader_epipe
PIPE_ATOMICITY_PASS case=large_nonblocking_short_write
PIPE_ATOMICITY_ALL_PASS";
    let passing = harness.xtest(
        &[
            "--json",
            "probe",
            "rv",
            "tests/probes/pipe-atomicity.c",
            "--libc",
            "musl",
        ],
        &[("FAKE_PROBE_LINES", pipe_lines)],
    );
    assert_eq!(
        passing.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&passing),
        stderr(&passing)
    );
    let document = json_document(&passing);
    let data = &document["data"];
    assert_eq!(data["builtin"], json!("pipe"));
    assert_eq!(data["exit_code"], json!(0));
    assert_eq!(data["errors"], json!([]));
    let target = &data["targets"][0];
    assert_eq!(target["builtin"], json!("pipe"));
    assert_eq!(target["kind"], json!("builtin"));
    assert_eq!(target["exit_code"], json!(0));
    assert_eq!(target["exit_class"], json!("success"));
    assert_eq!(target["errors"], json!([]));
    assert_eq!(target["assertions"]["status"], json!("passed"));
    assert_eq!(target["assertions"]["kind"], json!("pipe"));
    assert_eq!(target["assertions"]["errors"], json!([]));
    assert!(target["assertions"].get("TPASS").is_none());
    assert!(target["log"].as_str().is_some_and(|path| {
        fs::read_to_string(path)
            .unwrap()
            .contains("PIPE_ATOMICITY_ALL_PASS")
    }));
    assert!(stderr(&passing).contains("证据目录："));

    let failing = harness.xtest(
        &[
            "--json",
            "probe",
            "rv",
            "tests/probes/pipe-atomicity.c",
            "--libc",
            "musl",
        ],
        &[(
            "FAKE_PROBE_LINES",
            "PIPE_ATOMICITY_FAIL case=blocking_two_writer_atomicity",
        )],
    );
    assert_eq!(
        failing.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&failing),
        stderr(&failing)
    );
    let document = json_document(&failing);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("test_failure"));
    assert!(
        data["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|error| error.as_str().is_some_and(|text| text.contains("rv/musl")))),
        "{data}"
    );
    let target = &data["targets"][0];
    assert_eq!(target["builtin"], json!("pipe"));
    assert_eq!(target["exit_code"], json!(1));
    assert_eq!(target["exit_class"], json!("test_failure"));
    assert_eq!(target["assertions"]["status"], json!("failed"));
    assert!(
        target["assertions"]["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("pipe probe reported failure"))
            })),
        "{target}"
    );
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("pipe probe reported failure"))
            })),
        "{target}"
    );
    assert!(
        target["log"]
            .as_str()
            .is_some_and(|path| Path::new(path).is_file())
    );

    let unix = harness.xtest(
        &[
            "--json",
            "probe",
            "rv",
            "tests/probes/unix_abstract_bind_regression.c",
            "--libc",
            "all",
        ],
        &[(
            "FAKE_PROBE_LINES",
            "PASS all abstract socket lifetime regressions",
        )],
    );
    assert_eq!(
        unix.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&unix),
        stderr(&unix)
    );
    let document = json_document(&unix);
    let data = &document["data"];
    assert_eq!(data["builtin"], json!("unix"));
    let targets = data["targets"].as_array().unwrap();
    assert_eq!(targets.len(), 2);
    for target in targets {
        assert_eq!(target["builtin"], json!("unix"));
        assert_eq!(target["kind"], json!("builtin"));
        assert_eq!(target["assertions"]["status"], json!("passed"));
        assert_eq!(target["assertions"]["kind"], json!("unix"));
        assert_eq!(target["exit_code"], json!(0));
    }
}

#[test]
fn json_probe_guest_status_compile_failure_and_missing_log_fail_structurally() {
    let harness = Harness::new();
    let guest_failure = harness.xtest(
        &["probe", "rv", "--guest", "--json", "probe.c"],
        &[("FAKE_PROBE_GUEST_STATUS", "1")],
    );
    assert_eq!(
        guest_failure.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&guest_failure),
        stderr(&guest_failure)
    );
    let document = json_document(&guest_failure);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("probe"));
    assert_eq!(data["guest"], json!(true));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("test_failure"));
    assert!(
        data["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|error| error.as_str().is_some_and(|text| text.contains("rv/musl")))),
        "{data}"
    );
    let target = &data["targets"][0];
    assert_eq!(target["guest"], json!(true));
    assert_eq!(target["kind"], json!("guest"));
    assert_eq!(target["builtin"], json!(null));
    assert_eq!(target["compile"], json!(null));
    assert_eq!(target["exit_code"], json!(1));
    assert_eq!(target["exit_class"], json!("test_failure"));
    assert_eq!(target["summary"]["complete"], json!(false));
    assert_eq!(target["summary"]["guest_status"], json!([1]));
    assert_eq!(target["status"]["guest_status"], json!([1]));
    assert_eq!(target["assertions"]["status"], json!("not_applicable"));
    assert_eq!(target["assertions"]["kind"], json!("guest"));
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("guest status"))
            })),
        "{target}"
    );
    assert!(
        String::from_utf8_lossy(&guest_failure.stdout).contains("schema_version"),
        "{}",
        stdout(&guest_failure)
    );

    let compile_failure = harness.xtest(
        &["--json", "probe", "rv", "probe.c"],
        &[("FAKE_PROBE_COMPILE_FAIL", "1")],
    );
    assert_eq!(
        compile_failure.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&compile_failure),
        stderr(&compile_failure)
    );
    let document = json_document(&compile_failure);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    let target = &data["targets"][0];
    assert_eq!(target["exit_code"], json!(1));
    assert_eq!(target["exit_class"], json!("infrastructure_failure"));
    assert_eq!(target["compile"]["exit"], json!(1));
    assert_eq!(target["compile"]["error"], json!("fake compile failed"));
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("compilation failed"))
            })),
        "{target}"
    );
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("missing summary.json"))
            })),
        "{target}"
    );

    let missing_log = harness.xtest(
        &["--json", "probe", "rv", "probe.c"],
        &[("FAKE_PROBE_MISSING_LOG", "1")],
    );
    assert_eq!(
        missing_log.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&missing_log),
        stderr(&missing_log)
    );
    let document = json_document(&missing_log);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    let target = &data["targets"][0];
    assert_eq!(target["exit_code"], json!(1));
    assert_eq!(target["exit_class"], json!("infrastructure_failure"));
    assert_eq!(target["summary"]["complete"], json!(true));
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("missing probe log"))
            })),
        "{target}"
    );
    assert!(
        target["log"]
            .as_str()
            .is_some_and(|path| !Path::new(path).exists())
    );

    let builtin_missing_log = harness.xtest(
        &[
            "--json",
            "probe",
            "rv",
            "tests/probes/pipe-atomicity.c",
            "--libc",
            "musl",
        ],
        &[("FAKE_PROBE_MISSING_LOG", "1")],
    );
    assert_eq!(
        builtin_missing_log.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&builtin_missing_log),
        stderr(&builtin_missing_log)
    );
    let document = json_document(&builtin_missing_log);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    let target = &data["targets"][0];
    assert_eq!(target["exit_code"], json!(1));
    assert_eq!(target["exit_class"], json!("infrastructure_failure"));
    assert_eq!(target["assertions"]["status"], json!("failed"));
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("missing probe log"))
            })),
        "{target}"
    );
}

#[test]
fn json_probe_all_stops_at_failure_and_preserves_completed_targets() {
    let harness = Harness::new();
    let output = harness.xtest(
        &["--json", "probe", "all", "probe.c", "--libc", "all"],
        &[("FAKE_PROBE_FAIL_TARGET", "rv/glibc")],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("test_failure"));
    assert!(
        data["errors"].as_array().is_some_and(|errors| errors
            .iter()
            .any(|error| error.as_str().is_some_and(|text| text.contains("rv/glibc")))),
        "{data}"
    );
    let targets = data["targets"].as_array().unwrap();
    assert_eq!(
        targets
            .iter()
            .map(|target| (
                target["arch"].as_str().unwrap(),
                target["libc"].as_str().unwrap()
            ))
            .collect::<Vec<_>>(),
        [("rv", "musl"), ("rv", "glibc")]
    );
    assert_eq!(targets[0]["exit_code"], json!(0));
    assert_eq!(targets[0]["exit_class"], json!("success"));
    assert_eq!(targets[0]["errors"], json!([]));
    assert_eq!(targets[1]["exit_code"], json!(1));
    assert_eq!(targets[1]["exit_class"], json!("test_failure"));
    assert_eq!(targets[1]["summary"]["guest_status"], json!([1]));
    assert!(!targets[1]["errors"].as_array().unwrap().is_empty());
}

#[test]
fn run_preflight_missing_cases_fail_before_launch_with_all_names_and_no_evidence() {
    let harness = Harness::new();
    let calls = harness._tmp.path().join("preflight-missing-calls.jsonl");
    let plans = harness._tmp.path().join("preflight-missing-plans.jsonl");
    let results = harness._tmp.path().join("preflight-missing-results");
    let output = harness.xtest(
        &[
            "run",
            "all",
            "--libc",
            "both",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
            "only-rv-musl",
            "only-la-glibc",
            "absent",
        ],
        &[
            (
                "FAKE_PLAN_JSON_RV",
                r#"{"musl": ["good", "only-rv-musl"], "glibc": ["good"]}"#,
            ),
            (
                "FAKE_PLAN_JSON_LA",
                r#"{"musl": ["good"], "glibc": ["good", "only-la-glibc"]}"#,
            ),
            ("FAKE_CALL_LOG", calls.to_str().unwrap()),
            ("FAKE_PLAN_LOG", plans.to_str().unwrap()),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        "",
        "preflight failure must not print Campaign"
    );
    let err = stderr(&output);
    assert!(err.contains("run 预检失败"), "{err}");
    assert!(err.contains("缺失"), "{err}");
    for expected in [
        "[rv glibc] only-rv-musl",
        "[la musl] only-rv-musl",
        "[la glibc] only-rv-musl",
        "[rv musl] only-la-glibc",
        "[rv glibc] only-la-glibc",
        "[la musl] only-la-glibc",
        "[rv musl] absent",
        "[rv glibc] absent",
        "[la musl] absent",
        "[la glibc] absent",
    ] {
        assert!(err.contains(expected), "missing `{expected}`: {err}");
    }
    for hidden in [
        "[rv musl] only-rv-musl",
        "[la glibc] only-la-glibc",
        "[rv musl] good",
        "Campaign:",
    ] {
        assert!(!err.contains(hidden), "unexpected `{hidden}`: {err}");
    }
    assert!(
        !calls.exists(),
        "missing cases must fail before any QEMU launch"
    );
    assert_eq!(
        fs::read_dir(&results).unwrap().count(),
        0,
        "preflight failure must not leave campaign evidence"
    );
    let plan_lines: Vec<Value> = fs::read_to_string(&plans)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        plan_lines
            .iter()
            .map(|entry| entry["argv"].clone())
            .collect::<Vec<_>>(),
        [
            json!(["scripts/full_run.py", "--plan", "rv"]),
            json!(["scripts/full_run.py", "--plan", "la"])
        ]
    );
}

#[test]
fn json_run_preflight_missing_failure_is_pure_json_with_compatible_flags() {
    let harness = Harness::new();
    let calls = harness._tmp.path().join("preflight-json-calls.jsonl");
    let results = harness._tmp.path().join("preflight-json-results");
    let db = harness._tmp.path().join("preflight-json.sqlite3");
    let db_arg = db.display().to_string();
    let output = harness.xtest(
        &[
            "--json",
            "--db",
            &db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--quiet",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
            "present",
            "missing-json",
        ],
        &[
            ("FAKE_PLAN_JSON", r#"{"musl": ["present"], "glibc": []}"#),
            ("FAKE_CALL_LOG", calls.to_str().unwrap()),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("runner"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert_eq!(data["campaign"], json!(null));
    assert_eq!(data["attempts"], json!([]));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error.as_str().is_some_and(|text| {
                    text.contains("missing-json")
                        && text.contains("rv")
                        && text.contains("musl")
                        && text.contains("缺失")
                })
            })),
        "{data}"
    );
    let err = stderr(&output);
    assert!(err.contains("[rv musl] missing-json"), "{err}");
    assert!(!calls.exists());
    assert!(!db.exists());
    assert_eq!(
        fs::read_dir(&results).unwrap().count(),
        0,
        "JSON preflight failure must not leave campaign evidence"
    );
}

#[test]
fn run_preflight_discovery_failure_and_invalid_plan_are_clear_errors() {
    let harness = Harness::new();
    let non_json_calls = harness._tmp.path().join("preflight-fail-calls.jsonl");
    let failed = harness.xtest(
        &["run", "rv", "--libc", "musl", "--no-import", "good"],
        &[
            ("FAKE_PLAN_FAIL", "public disk discovery crashed"),
            ("FAKE_CALL_LOG", non_json_calls.to_str().unwrap()),
        ],
    );
    assert_eq!(
        failed.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&failed),
        stderr(&failed)
    );
    assert_eq!(stdout(&failed), "");
    let err = stderr(&failed);
    assert!(err.contains("发现命令失败"), "{err}");
    assert!(err.contains("public disk discovery crashed"), "{err}");
    assert!(err.contains("rv"), "{err}");
    assert!(!non_json_calls.exists());

    let json_calls = harness._tmp.path().join("preflight-invalid-calls.jsonl");
    let invalid = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "good",
        ],
        &[
            ("FAKE_PLAN_INVALID", "{not json"),
            ("FAKE_CALL_LOG", json_calls.to_str().unwrap()),
        ],
    );
    assert_eq!(
        invalid.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&invalid),
        stderr(&invalid)
    );
    let document = json_document(&invalid);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("runner"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    assert!(
        data["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("不是合法 JSON") && text.contains("rv"))
            })),
        "{data}"
    );
    assert!(stderr(&invalid).contains("不是合法 JSON"));
    assert!(!json_calls.exists());

    let malformed = harness.xtest(
        &[
            "--json",
            "run",
            "rv",
            "--libc",
            "musl",
            "--no-import",
            "good",
        ],
        &[("FAKE_PLAN_JSON", r#"{"musl": "not-a-list"}"#)],
    );
    assert_eq!(malformed.status.code(), Some(1));
    let document = json_document(&malformed);
    assert!(
        document["data"]["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error
                    .as_str()
                    .is_some_and(|text| text.contains("不是合法 JSON") && text.contains("rv"))
            })),
        "{document}"
    );
}

#[test]
fn run_preflight_success_keeps_duplicate_order_summary_import_and_exit_code() {
    let harness = Harness::new();
    let db = harness._tmp.path().join("preflight-success.sqlite3");
    let db_arg = db.display().to_string();
    let calls = harness._tmp.path().join("preflight-success-calls.jsonl");
    let plans = harness._tmp.path().join("preflight-success-plans.jsonl");
    let results = harness._tmp.path().join("preflight-success-results");
    let output = harness.xtest(
        &[
            "--db",
            &db_arg,
            "run",
            "rv",
            "--libc",
            "musl",
            "--results-dir",
            results.to_str().unwrap(),
            "good",
            "good",
            "bad",
            "good",
        ],
        &[
            ("FAKE_TFAIL_CASES", "bad"),
            ("FAKE_CALL_LOG", calls.to_str().unwrap()),
            ("FAKE_PLAN_LOG", plans.to_str().unwrap()),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let out = stdout(&output);
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    assert!(
        out.contains("结果：测试完成，但存在测试失败（退出码 2）"),
        "{out}"
    );
    assert!(out.contains("失败 TPASS=0 TFAIL=1"), "{out}");
    let ids = output_ids(&out);
    assert_eq!(ids.len(), 1, "{out}");
    let commands = report_commands(&out);
    assert_eq!(commands, [format!("xtest --db {db_arg} report {}", ids[0])]);
    let report = harness.run_output_command(&commands[0]);
    assert_success(&report, "report after preflight success");
    assert!(stdout(&report).contains("[rv musl] bad: 失败"));

    let launches: Vec<Value> = fs::read_to_string(&calls)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(launches.len(), 1);
    assert_eq!(launches[0]["cases"], json!(["good", "good", "bad", "good"]));
    assert_eq!(
        fs::read_to_string(&plans).unwrap().lines().count(),
        1,
        "runner preflight discovers once for the requested arch"
    );
}

#[test]
fn closed_json_stdout_pipe_exits_successfully() {
    use std::{io::Read as _, process::Stdio};

    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("broken-pipe.sqlite3");
    let run = xtest::model::Run {
        id: "large-report".into(),
        fingerprint: "large-report-fingerprint".into(),
        directory: "/tmp/large-report".into(),
        mode: "runner".into(),
        manifest: json!({"arch": "rv", "expected": {"musl": []}}),
        attempts: (0..600)
            .map(|index| xtest::model::Attempt {
                name: format!("{index:04}-{}", "x".repeat(240)),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let mut store = Store::open(&db).await.unwrap();
            store.put(&run).await.unwrap();
        });

    let mut child = Command::new(env!("CARGO_BIN_EXE_xtest"))
        .args([
            "--db",
            db.to_str().unwrap(),
            "--json",
            "report",
            "large-report",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdout.take().unwrap();
    let mut prefix = [0u8; 10];
    pipe.read_exact(&mut prefix).unwrap();
    drop(pipe);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "status={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let evidence = tmp.path().join("large-evidence");
    fs::create_dir(&evidence).unwrap();
    let names: Vec<String> = (0..600)
        .map(|index| format!("{index:04}-{}", "x".repeat(240)))
        .collect();
    fs::write(
        evidence.join("manifest.json"),
        serde_json::to_vec(&json!({
            "arch": "rv",
            "run_id": "large-evidence",
            "revision": "f".repeat(40),
            "mode": "runner",
            "expected": {"musl": names},
            "replay": {"libc": "musl", "cases": names},
            "environment": {"SNAPSHOT": "y"},
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        evidence.join("summary.json"),
        serde_json::to_vec(&json!({
            "mode": "runner",
            "complete": true,
            "ltp": {"musl": {
                "expected": 600, "started": 600, "statuses": 600,
                "nonzero": 0, "timeouts": 0
            }},
        }))
        .unwrap(),
    )
    .unwrap();
    let mut log = String::from("#### OS COMP TEST GROUP START ltp-musl ####\n");
    for name in &names {
        log.push_str(&format!(
            "RUN LTP CASE {name}\n{name}.c:1: TPASS: ok\nFAIL LTP CASE {name} : 0\n"
        ));
    }
    log.push_str("#### OS COMP TEST GROUP END ltp-musl ####\n");
    fs::write(evidence.join("rv.log"), log).unwrap();
    let unused_db = tmp.path().join("unused/direct-broken-pipe.sqlite3");
    let mut child = Command::new(env!("CARGO_BIN_EXE_xtest"))
        .args([
            "--db",
            unused_db.to_str().unwrap(),
            "--json",
            "report",
            evidence.to_str().unwrap(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdout.take().unwrap();
    let mut prefix = [0u8; 10];
    pipe.read_exact(&mut prefix).unwrap();
    drop(pipe);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "status={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!unused_db.exists());
}

#[test]
fn simulated_runs_use_private_resource_pool_and_respect_explicit_pool() {
    let harness = Harness::new();
    let blocked = harness._tmp.path().join("blocked-resources");
    let pool = ResourcePool::open(&blocked, ResourceConfig::new(1, 64).unwrap()).unwrap();
    let _lease = pool
        .try_acquire_vm(VmRequest::timing_exclusive(1024, PortRequest::Disabled))
        .unwrap();

    let denied = harness.xtest(
        &["run", "rv", "--libc", "musl", "--no-import", "m1"],
        &[("XTEST_RESOURCE_DIR", blocked.to_str().unwrap())],
    );
    assert_ne!(denied.status.code(), Some(0), "stderr={}", stderr(&denied));
    assert!(
        stderr(&denied).contains("a timing experiment holds exclusive VM admission"),
        "{}",
        stderr(&denied)
    );

    let isolated = harness.xtest(&["run", "rv", "--libc", "musl", "--no-import", "m1"], &[]);
    assert_success(&isolated, "isolated fake run");
}

#[test]
fn probe_timing_exclusive_conflict_fails_before_preparing_evidence() {
    let harness = Harness::new();
    let blocked = harness._tmp.path().join("blocked-probe-resources");
    let pool = ResourcePool::open(&blocked, ResourceConfig::new(1, 64).unwrap()).unwrap();
    let _lease = pool
        .try_acquire_vm(VmRequest::timing_exclusive(1024, PortRequest::Disabled))
        .unwrap();
    let calls = harness._tmp.path().join("probe-conflict-calls.jsonl");
    let calls_arg = calls.display().to_string();

    let output = harness.xtest(
        &["--json", "probe", "rv", "probe.c"],
        &[
            ("XTEST_RESOURCE_DIR", blocked.to_str().unwrap()),
            ("FAKE_CALL_LOG", calls_arg.as_str()),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    let document = json_document(&output);
    let data = &document["data"];
    assert_eq!(data["mode"], json!("probe"));
    assert_eq!(data["exit_code"], json!(1));
    assert_eq!(data["exit_class"], json!("infrastructure_failure"));
    let target = &data["targets"][0];
    assert_eq!(target["arch"], json!("rv"));
    assert_eq!(target["libc"], json!("musl"));
    assert_eq!(target["exit_code"], json!(1));
    assert_eq!(target["exit_class"], json!("infrastructure_failure"));
    assert!(
        target["errors"]
            .as_array()
            .is_some_and(|errors| errors.iter().any(|error| {
                error.as_str().is_some_and(|text| {
                    text.contains("a timing experiment holds exclusive VM admission")
                })
            })),
        "{target}"
    );
    let evidence = Path::new(target["evidence"].as_str().expect("probe evidence path"));
    assert!(
        !evidence.exists(),
        "admission conflict must fail before evidence preparation: {}",
        evidence.display()
    );
    assert!(
        !calls.exists(),
        "admission conflict must not launch the probe: {}",
        calls.display()
    );
}

#[test]
fn full_does_not_call_runner_preflight() {
    let harness = Harness::new();
    let calls = harness._tmp.path().join("full-no-preflight-calls.jsonl");
    let plans = harness._tmp.path().join("full-no-preflight-plans.jsonl");
    let results = harness._tmp.path().join("full-no-preflight-results");
    let output = harness.xtest(
        &[
            "full",
            "rv",
            "--no-import",
            "--results-dir",
            results.to_str().unwrap(),
        ],
        &[
            ("FAKE_CALL_LOG", calls.to_str().unwrap()),
            ("FAKE_PLAN_LOG", plans.to_str().unwrap()),
        ],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        stdout(&output),
        stderr(&output)
    );
    assert_eq!(
        fs::read_to_string(&plans).unwrap().lines().count(),
        1,
        "full only calls its existing plan discovery"
    );
    assert_eq!(fs::read_to_string(&calls).unwrap().lines().count(), 1);
}

fn wait_for_marker(child: &mut std::process::Child, marker: &Path) {
    use std::time::{Duration, Instant};
    let deadline = Instant::now() + Duration::from_secs(10);
    while !marker.exists() && Instant::now() < deadline {
        assert!(
            child.try_wait().unwrap().is_none(),
            "xtest exited before reaching ready state"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(marker.exists(), "xtest did not reach ready state");
}

fn human_evidence_dir(text: &str) -> PathBuf {
    text.lines()
        .find_map(|line| line.trim().strip_prefix("证据目录：").map(PathBuf::from))
        .unwrap_or_else(|| panic!("缺少证据目录行：{text}"))
}

#[test]
fn default_human_run_full_and_report_do_not_repeat_english_outcome_tokens() {
    let harness = Harness::new();
    let repeated = [
        "（passing）",
        "（failed）",
        "（timeout）",
        "（skipped）",
        "（not_run）",
    ];
    let run = harness.xtest(
        &["run", "rv", "--libc", "musl", "--no-import", "good", "bad"],
        &[("FAKE_TFAIL_CASES", "bad")],
    );
    assert_eq!(run.status.code(), Some(2), "{}", stderr(&run));
    let out = stdout(&run);
    assert!(out.contains("通过 TPASS=1 TFAIL=0"), "{out}");
    assert!(out.contains("失败 TPASS=0 TFAIL=1"), "{out}");
    assert!(out.contains("TFAIL rv.log:"), "{out}");
    for token in repeated {
        assert!(!out.contains(token), "{token} in {out}");
    }
    let campaign = campaign_path(&out);
    let attempt = Campaign::open(&campaign)
        .unwrap()
        .attempt_directories(&campaign)
        .unwrap()
        .remove(0);
    let report = harness.xtest(&["report", attempt.path.to_str().unwrap()], &[]);
    assert_success(&report, "human report");
    let reported = stdout(&report);
    assert!(reported.contains("通过 TPASS=1 TFAIL=0"), "{reported}");
    assert!(reported.contains("失败 TPASS=0 TFAIL=1"), "{reported}");
    for token in repeated {
        assert!(!reported.contains(token), "{token} in {reported}");
    }

    let full = harness.xtest(
        &["full", "rv", "--no-import"],
        &[("FAKE_TFAIL_CASES", "m1")],
    );
    assert_eq!(full.status.code(), Some(2), "{}", stderr(&full));
    let out = stdout(&full);
    assert!(out.contains("失败 TPASS=0 TFAIL=1"), "{out}");
    assert!(out.contains("通过 TPASS=1 TFAIL=0"), "{out}");
    for token in repeated {
        assert!(!out.contains(token), "{token} in {out}");
    }
}

#[test]
fn probe_default_human_summaries_cover_builtin_custom_and_guest_targets() {
    let harness = Harness::new();
    let pipe_lines = "\
PIPE_ATOMICITY_PASS case=blocking_two_writer_atomicity
PIPE_ATOMICITY_PASS case=nonblocking_insufficient_space_eagain_no_partial
PIPE_ATOMICITY_PASS case=nonblocking_sufficient_space_full_write
PIPE_ATOMICITY_PASS case=resize_wakes_blocked_writer
PIPE_ATOMICITY_PASS case=closed_reader_epipe
PIPE_ATOMICITY_PASS case=large_nonblocking_short_write
PIPE_ATOMICITY_ALL_PASS";

    let custom = harness.xtest(
        &["probe", "rv", "probe.c"],
        &[("FAKE_PROCESS_OUTPUT", "probe-human-noise")],
    );
    assert_success(&custom, "custom human probe");
    let out = stdout(&custom);
    let err = stderr(&custom);
    assert!(out.contains("[rv musl] 自定义探针"), "{out}");
    assert!(out.contains("结果：通过"), "{out}");
    assert!(
        out.contains("断言：不适用（自定义探针不套用 LTP 断言计数"),
        "{out}"
    );
    assert!(out.contains("证据目录："), "{out}");
    assert!(out.contains("过程日志："), "{out}");
    assert!(!out.contains("TPASS="), "{out}");
    assert!(!out.contains("TFAIL="), "{out}");
    assert!(!out.contains("probe-human-noise"), "{out}");
    assert!(!err.contains("probe-human-noise"), "{err}");
    let process_log = human_evidence_dir(&out).join("process.log");
    let text = fs::read_to_string(process_log).unwrap();
    assert!(text.contains("launcher-stdout:probe-human-noise"), "{text}");
    assert!(text.contains("launcher-stderr:probe-human-noise"), "{text}");

    let guest = harness.xtest(
        &["probe", "rv", "--guest", "probe.c"],
        &[("FAKE_PROBE_GUEST_STATUS", "2")],
    );
    assert_eq!(guest.status.code(), Some(1), "{}", stderr(&guest));
    let out = stdout(&guest);
    assert!(out.contains("[rv musl] 客体脚本（guest）"), "{out}");
    assert!(out.contains("结果：失败"), "{out}");
    assert!(
        out.contains("断言：不适用（guest 脚本不套用 LTP 断言计数"),
        "{out}"
    );
    assert!(out.contains("原因：客体退出状态异常：2"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    assert!(!out.contains("TPASS="), "{out}");

    let compile = harness.xtest(
        &["probe", "rv", "probe.c"],
        &[("FAKE_PROBE_COMPILE_FAIL", "1")],
    );
    assert_eq!(compile.status.code(), Some(1), "{}", stderr(&compile));
    let out = stdout(&compile);
    assert!(out.contains("结果：失败"), "{out}");
    assert!(out.contains("编译错误：fake compile failed"), "{out}");
    assert!(out.contains("原因："), "{out}");
    assert!(out.contains("证据目录："), "{out}");

    let builtin = harness.xtest(
        &[
            "probe",
            "rv",
            "tests/probes/pipe-atomicity.c",
            "--libc",
            "musl",
        ],
        &[("FAKE_PROBE_LINES", pipe_lines)],
    );
    assert_success(&builtin, "builtin human probe");
    let out = stdout(&builtin);
    assert!(out.contains("[rv musl] 内置探针（pipe）"), "{out}");
    assert!(out.contains("结果：通过"), "{out}");
    assert!(out.contains("内置专用验收：通过"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    assert!(!out.contains("TPASS="), "{out}");

    let builtin_fail = harness.xtest(
        &[
            "probe",
            "rv",
            "tests/probes/pipe-atomicity.c",
            "--libc",
            "musl",
        ],
        &[(
            "FAKE_PROBE_LINES",
            "PIPE_ATOMICITY_FAIL case=blocking_two_writer_atomicity",
        )],
    );
    assert_eq!(
        builtin_fail.status.code(),
        Some(1),
        "{}",
        stderr(&builtin_fail)
    );
    let out = stdout(&builtin_fail);
    assert!(out.contains("结果：失败"), "{out}");
    assert!(out.contains("内置专用验收：失败"), "{out}");
    assert!(out.contains("pipe probe reported failure"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
}

#[test]
fn probe_process_output_quiet_verbose_and_json_purity_are_unified() {
    let harness = Harness::new();
    let default = harness.xtest(
        &["probe", "rv", "probe.c"],
        &[("FAKE_PROCESS_OUTPUT", "probe-default-token")],
    );
    assert_success(&default, "default probe");
    assert!(!stdout(&default).contains("probe-default-token"));
    assert!(!stderr(&default).contains("probe-default-token"));
    let log = human_evidence_dir(&stdout(&default)).join("process.log");
    let text = fs::read_to_string(&log).unwrap();
    assert!(
        text.contains("launcher-stdout:probe-default-token"),
        "{text}"
    );
    assert!(
        text.contains("launcher-stderr:probe-default-token"),
        "{text}"
    );

    let verbose = harness.xtest(
        &["probe", "rv", "probe.c", "--verbose"],
        &[("FAKE_PROCESS_OUTPUT", "probe-verbose-token")],
    );
    assert_success(&verbose, "verbose probe");
    assert!(!stdout(&verbose).contains("probe-verbose-token"));
    assert!(stdout(&verbose).contains("证据目录："));
    assert!(stderr(&verbose).contains("launcher-stdout:probe-verbose-token"));
    assert!(stderr(&verbose).contains("launcher-stderr:probe-verbose-token"));
    let log = human_evidence_dir(&stdout(&verbose)).join("process.log");
    let text = fs::read_to_string(&log).unwrap();
    assert!(
        text.contains("launcher-stdout:probe-verbose-token"),
        "{text}"
    );

    let quiet = harness.xtest(
        &["probe", "rv", "probe.c", "--quiet"],
        &[("FAKE_PROCESS_OUTPUT", "probe-quiet-token")],
    );
    assert_success(&quiet, "quiet probe");
    let out = stdout(&quiet);
    let err = stderr(&quiet);
    assert!(out.contains("[rv musl] 自定义探针"), "{out}");
    assert!(out.contains("结果：通过"), "{out}");
    assert!(out.contains("证据目录："), "{out}");
    for forbidden in ["开始执行", "心跳：", "耗时 ", "probe-quiet-token"] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
    }

    let quiet_verbose = harness.xtest(
        &["probe", "rv", "probe.c", "--quiet", "--verbose"],
        &[("FAKE_PROCESS_OUTPUT", "probe-quiet-verbose-token")],
    );
    assert_success(&quiet_verbose, "quiet verbose probe");
    assert!(!stdout(&quiet_verbose).contains("probe-quiet-verbose-token"));
    assert!(stdout(&quiet_verbose).contains("结果：通过"));
    let err = stderr(&quiet_verbose);
    assert!(
        err.contains("launcher-stdout:probe-quiet-verbose-token"),
        "{err}"
    );
    assert!(
        err.contains("launcher-stderr:probe-quiet-verbose-token"),
        "{err}"
    );
    for forbidden in ["开始执行", "心跳：", "耗时 "] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
    }

    let json_verbose = harness.xtest(
        &["--json", "probe", "rv", "probe.c", "--verbose"],
        &[("FAKE_PROCESS_OUTPUT", "probe-json-verbose-token")],
    );
    assert_success(&json_verbose, "json verbose probe");
    json_document(&json_verbose);
    assert!(!stdout(&json_verbose).contains("probe-json-verbose-token"));
    let err = stderr(&json_verbose);
    assert!(
        err.contains("launcher-stdout:probe-json-verbose-token"),
        "{err}"
    );
    assert!(
        err.contains("launcher-stderr:probe-json-verbose-token"),
        "{err}"
    );
    assert!(err.contains("证据目录："), "{err}");
}

#[test]
fn probe_and_run_emit_timed_heartbeats_on_stderr_and_quiet_suppresses_them() {
    use std::process::Stdio;
    use std::thread;
    use std::time::Duration;

    let harness = Harness::new();
    let ready = harness._tmp.path().join("probe-hb-ready");
    let release = harness._tmp.path().join("probe-hb-release");
    let ready_arg = ready.display().to_string();
    let release_arg = release.display().to_string();
    let mut child = harness
        .command(
            &["probe", "rv", "probe.c"],
            &[
                ("FAKE_BLOCK_ARCH", "rv"),
                ("FAKE_BLOCK_READY", ready_arg.as_str()),
                ("FAKE_BLOCK_RELEASE", release_arg.as_str()),
                ("XTEST_HEARTBEAT_INTERVAL_SECS", "0.05"),
            ],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for_marker(&mut child, &ready);
    thread::sleep(Duration::from_millis(250));
    fs::write(&release, "go").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(err.contains("心跳：已耗时"), "{err}");
    assert!(err.contains("当前阶段：probe [rv musl]"), "{err}");
    assert!(!out.contains("心跳："), "{out}");
    assert!(out.contains("证据目录："), "{out}");

    let quiet_ready = harness._tmp.path().join("probe-hb-quiet-ready");
    let quiet_release = harness._tmp.path().join("probe-hb-quiet-release");
    let quiet_ready_arg = quiet_ready.display().to_string();
    let quiet_release_arg = quiet_release.display().to_string();
    let mut child = harness
        .command(
            &["probe", "rv", "probe.c", "--quiet"],
            &[
                ("FAKE_BLOCK_ARCH", "rv"),
                ("FAKE_BLOCK_READY", quiet_ready_arg.as_str()),
                ("FAKE_BLOCK_RELEASE", quiet_release_arg.as_str()),
                ("XTEST_HEARTBEAT_INTERVAL_SECS", "0.05"),
            ],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for_marker(&mut child, &quiet_ready);
    thread::sleep(Duration::from_millis(250));
    fs::write(&quiet_release, "go").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(!err.contains("心跳："), "{err}");
    assert!(!err.contains("开始执行"), "{err}");
    assert!(!err.contains("耗时 "), "{err}");
    assert!(out.contains("结果：通过"), "{out}");

    // JSON run heartbeat stays on stderr while stdout remains one document.
    let run_ready = harness._tmp.path().join("run-hb-ready");
    let run_release = harness._tmp.path().join("run-hb-release");
    let run_ready_arg = run_ready.display().to_string();
    let run_release_arg = run_release.display().to_string();
    let results = harness._tmp.path().join("run-hb-results");
    let mut child = harness
        .command(
            &[
                "--json",
                "run",
                "all",
                "--libc",
                "musl",
                "--no-import",
                "--results-dir",
                results.to_str().unwrap(),
                "good",
            ],
            &[
                ("FAKE_BLOCK_ARCH", "la"),
                ("FAKE_BLOCK_READY", run_ready_arg.as_str()),
                ("FAKE_BLOCK_RELEASE", run_release_arg.as_str()),
                ("XTEST_HEARTBEAT_INTERVAL_SECS", "0.05"),
            ],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for_marker(&mut child, &run_ready);
    thread::sleep(Duration::from_millis(250));
    fs::write(&run_release, "go").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    json_document(&output);
    let err = stderr(&output);
    assert!(err.contains("心跳：已耗时"), "{err}");
    assert!(
        err.contains("当前阶段：runner 第 2/2 组 [la musl]"),
        "{err}"
    );
    assert!(!stdout(&output).contains("心跳："));

    // Quiet run suppresses progress and heartbeat while preserving the result.
    let quiet_run_ready = harness._tmp.path().join("run-hb-quiet-ready");
    let quiet_run_release = harness._tmp.path().join("run-hb-quiet-release");
    let quiet_run_ready_arg = quiet_run_ready.display().to_string();
    let quiet_run_release_arg = quiet_run_release.display().to_string();
    let quiet_results = harness._tmp.path().join("run-hb-quiet-results");
    let mut child = harness
        .command(
            &[
                "run",
                "all",
                "--libc",
                "musl",
                "--no-import",
                "--quiet",
                "--results-dir",
                quiet_results.to_str().unwrap(),
                "good",
            ],
            &[
                ("FAKE_BLOCK_ARCH", "la"),
                ("FAKE_BLOCK_READY", quiet_run_ready_arg.as_str()),
                ("FAKE_BLOCK_RELEASE", quiet_run_release_arg.as_str()),
                ("XTEST_HEARTBEAT_INTERVAL_SECS", "0.05"),
            ],
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for_marker(&mut child, &quiet_run_ready);
    thread::sleep(Duration::from_millis(250));
    fs::write(&quiet_run_release, "go").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    let err = stderr(&output);
    assert!(out.contains("测试完成（执行覆盖完整）"), "{out}");
    for forbidden in ["心跳：", "第 2/2 组", "开始执行", "耗时 "] {
        assert!(!err.contains(forbidden), "{forbidden} in {err}");
    }
}
