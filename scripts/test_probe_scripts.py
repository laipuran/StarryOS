import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"


def load_probe_checks():
    spec = importlib.util.spec_from_file_location("probe_checks", SCRIPTS / "probe_checks.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


probe_checks = load_probe_checks()

FAKE_XTEST = r'''#!/usr/bin/env python3
import json, os, sys, tempfile, time
from pathlib import Path

argv = sys.argv[1:]
assert argv and argv[0] == "probe", argv
arch = argv[1]
libc = "musl"
for index, value in enumerate(argv):
    if value == "--libc":
        libc = argv[index + 1]
capture = os.getenv("FAKE_XTEST_CAPTURE")
if capture:
    Path(capture).write_text(json.dumps({
        "cwd": os.getcwd(),
        "args": argv,
        "env": {key: os.environ.get(key) for key in ("MEM", "SMP", "HOSTFWD_PORT", "SNAPSHOT")},
        "task": os.environ.get("XTEST_TASK"),
    }), encoding="utf-8")
mode = os.getenv("FAKE_PROBE_MODE", "ok")
if mode == "fail_exit":
    raise SystemExit(7)
if mode == "sleep":
    time.sleep(5)
if mode == "no_evidence":
    raise SystemExit(0)
libcs = ["musl", "glibc"] if libc == "all" else [libc]
if mode == "one_libc" and len(libcs) > 1:
    libcs = libcs[:1]
pipe_cases = [
    "blocking_two_writer_atomicity",
    "nonblocking_insufficient_space_eagain_no_partial",
    "nonblocking_sufficient_space_full_write",
    "large_nonblocking_short_write",
    "resize_wakes_blocked_writer",
    "closed_reader_epipe",
]
for abi in libcs:
    directory = Path(tempfile.mkdtemp(prefix="fake-probe-", dir=os.getenv("FAKE_EVIDENCE_ROOT")))
    if "pipe-atomicity.c" in argv[2]:
        lines = [f"PIPE_ATOMICITY_PASS case={case}" for case in pipe_cases]
        if mode == "missing_assertion":
            lines = lines[:-1]
        lines.append("PIPE_ATOMICITY_ALL_PASS")
        if mode == "fail_line":
            lines.append("PIPE_ATOMICITY_FAIL case=x reason=y errno=1")
    else:
        lines = ["PASS all abstract socket lifetime regressions"]
        if mode == "missing_assertion":
            lines = ["PASS one assertion"]
        if mode == "fail_line":
            lines.insert(0, "FAIL: injected")
    (directory / f"{arch}.log").write_text("\n".join(lines) + "\n", encoding="utf-8")
    manifest = {
        "arch": arch,
        "environment": {"SNAPSHOT": "y"},
        "launch_check": "passed",
        "qemu_command": ["qemu-system-riscv64", "-snapshot"],
        "artifact_conflicts": [],
        "replay": {"libc": abi},
    }
    summary = {"complete": True, "guest_status": [0], "errors": []}
    if mode == "bad_summary":
        summary["guest_status"] = [1]
        if abi == libcs[0]:
            summary["complete"] = False
            summary["errors"] = ["injected"]
    (directory / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")
    (directory / "summary.json").write_text(json.dumps(summary), encoding="utf-8")
    print(f"Evidence: {directory}", flush=True)
'''


class WrapperCase(unittest.TestCase):
    script = ""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.temp = Path(tmp.name).resolve()
        self.root = self.temp / "repo"
        (self.root / "scripts").mkdir(parents=True)
        for name in (
            "task-lock.sh", "task_lock.py", "probe_checks.py", self.script,
        ):
            shutil.copy2(SCRIPTS / name, self.root / "scripts" / name)
        self.evidence = self.temp / "evidence"
        self.evidence.mkdir()
        self.capture = self.temp / "capture.json"
        self.install_xtest()

    def install_xtest(self):
        binary = self.root / "tools/xtest/target/debug/xtest"
        binary.parent.mkdir(parents=True)
        binary.write_text(FAKE_XTEST, encoding="utf-8")
        binary.chmod(0o755)
        return binary

    def env(self, **overrides):
        values = {
            "PATH": f"{self.root / 'tools/xtest/target/debug'}:{os.environ['PATH']}",
            "FAKE_XTEST_CAPTURE": str(self.capture),
            "FAKE_EVIDENCE_ROOT": str(self.evidence),
            "MEM": "2G",
            "SMP": "3",
            "HOSTFWD_PORT": "15543",
            "SNAPSHOT": "y",
        }
        values.update({key: str(value) for key, value in overrides.items()})
        return values

    def run_wrapper(self, args, env=None, cwd=None):
        if self.capture.exists():
            self.capture.unlink()
        return subprocess.run(
            ["bash", str(self.root / "scripts" / self.script), *args],
            cwd=cwd or self.temp,
            env={**os.environ, **(env or self.env())},
            capture_output=True,
            text=True,
            timeout=15,
        )

    def captured(self):
        self.assertTrue(self.capture.is_file())
        return json.loads(self.capture.read_text(encoding="utf-8"))


class PipeWrapperTest(WrapperCase):
    cases = (
        "blocking_two_writer_atomicity",
        "nonblocking_insufficient_space_eagain_no_partial",
        "nonblocking_sufficient_space_full_write",
        "resize_wakes_blocked_writer",
        "closed_reader_epipe",
    )
    script = "test-pipe-atomicity.sh"

    def test_usage_rejects_bad_arch_or_snapshot_before_xtest(self):
        for args, env in (
            ([], self.env()),
            (["bad"], self.env()),
            (["rv", "extra"], self.env()),
            (["rv"], self.env(SNAPSHOT="n")),
        ):
            with self.subTest(args=args):
                result = self.run_wrapper(args, env=env)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertFalse(self.capture.exists())

    def test_maps_probe_and_retains_assertion_checks(self):
        result = self.run_wrapper(
            ["--input", "scripts", "--input", "tests/probes", "la"],
            env=self.env(MEM="2G", SMP="3", HOSTFWD_PORT="15543"),
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Pipe atomicity regression passed on la", result.stdout)
        data = self.captured()
        self.assertEqual(data["cwd"], str(self.root))
        self.assertEqual(
            data["args"],
            [
                "probe", "la", "tests/probes/pipe-atomicity.c", "--libc", "musl",
                "--cflag=-std=gnu11", "--cflag=-O2", "--cflag=-static", "--cflag=-pthread",
                "--input", "scripts", "--input", "tests/probes",
            ],
        )
        self.assertEqual(data["env"]["MEM"], "2G")
        self.assertEqual(data["env"]["SMP"], "3")
        self.assertEqual(data["env"]["HOSTFWD_PORT"], "15543")
        self.assertIn("task", data)

    def test_boundary_failures_propagate(self):
        for mode, needle in (
            ("missing_assertion", "missing pipe assertion"),
            ("bad_summary", "incomplete"),
            ("fail_line", "PIPE_ATOMICITY_FAIL"),
        ):
            with self.subTest(mode=mode):
                result = self.run_wrapper(
                    ["rv"], env=self.env(FAKE_PROBE_MODE=mode)
                )
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(needle, result.stderr)
        result = self.run_wrapper(["rv"], env=self.env(FAKE_PROBE_MODE="fail_exit"))
        self.assertEqual(result.returncode, 7)
        result = self.run_wrapper(["rv"], env=self.env(FAKE_PROBE_MODE="no_evidence"))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("one evidence", result.stderr)
        result = self.run_wrapper(
            ["rv"], env=self.env(FAKE_PROBE_MODE="sleep", PIPE_TEST_TIMEOUT="0.1")
        )
        self.assertEqual(result.returncode, 124)

    def test_builds_missing_binary_from_repository_root(self):
        binary = self.root / "tools/xtest/target/debug/xtest"
        binary.unlink()
        bin_dir = self.temp / "bin"
        bin_dir.mkdir()
        cargo = bin_dir / "cargo"
        cargo.write_text(
            f"""#!/usr/bin/env python3
import os, shutil
assert os.getcwd() == {str(self.root)!r}
target = {str(binary)!r}
os.makedirs(os.path.dirname(target), exist_ok=True)
open(target, 'w').write({FAKE_XTEST!r})
os.chmod(target, 0o755)
""",
            encoding="utf-8",
        )
        cargo.chmod(0o755)
        env = self.env(PATH=f"{bin_dir}:{os.environ['PATH']}")
        result = self.run_wrapper(["rv"], env=env)
        self.assertEqual(result.returncode, 0, result.stderr)


class UnixWrapperTest(WrapperCase):
    script = "test-unix-abstract-bind.sh"

    def test_usage_and_environment_boundaries(self):
        for args, env in (
            ([], self.env()),
            (["bad"], self.env()),
            (["rv"], self.env(SNAPSHOT="n")),
            (["rv"], self.env(CI_TEST="y")),
            (["rv"], self.env(EXTRA_DISK="other.img")),
        ):
            with self.subTest(args=args, env=env):
                result = self.run_wrapper(args, env=env)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertFalse(self.capture.exists())

    def test_maps_all_libcs_and_strict_flags_then_checks_both_evidences(self):
        result = self.run_wrapper(
            ["--input", "tests/probes", "la"],
            env=self.env(MEM="2G", SMP="3", HOSTFWD_PORT="15544"),
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Unix abstract bind regression passed on la", result.stdout)
        data = self.captured()
        self.assertEqual(data["cwd"], str(self.root))
        self.assertEqual(
            data["args"],
            [
                "probe", "la", "tests/probes/unix_abstract_bind_regression.c",
                "--libc", "all",
                "--cflag=-std=c11", "--cflag=-static", "--cflag=-O2",
                "--cflag=-Wall", "--cflag=-Wextra", "--cflag=-Werror",
                "--cflag=-pthread", "--input", "tests/probes",
            ],
        )
        self.assertEqual(data["env"]["HOSTFWD_PORT"], "15544")

    def test_failure_boundaries_and_force_failure_hook(self):
        for mode, needle in (
            ("bad_summary", "incomplete"),
            ("missing_assertion", "missing abstract socket final assertion"),
            ("fail_line", "reported FAIL"),
        ):
            with self.subTest(mode=mode):
                result = self.run_wrapper(
                    ["rv"], env=self.env(FAKE_PROBE_MODE=mode)
                )
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(needle, result.stderr)
        result = self.run_wrapper(["rv"], env=self.env(FAKE_PROBE_MODE="one_libc"))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Expected musl and glibc", result.stderr)
        result = self.run_wrapper(["rv"], env=self.env(FAKE_PROBE_MODE="fail_exit"))
        self.assertEqual(result.returncode, 7)
        result = self.run_wrapper(
            ["rv"], env=self.env(UNIX_ABSTRACT_BIND_TEST_FORCE_FAILURE="1")
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("INTENTIONAL guest regression failure requested", result.stderr)


class ProbeBoundaryTest(unittest.TestCase):
    def evidence(self, root, arch="rv", libc="musl", *, log, summary=None, manifest=None):
        directory = root / f"{arch}-{libc}-{len(list(root.iterdir()))}"
        directory.mkdir()
        base_manifest = {
            "arch": arch,
            "environment": {"SNAPSHOT": "y"},
            "launch_check": "passed",
            "qemu_command": ["qemu-system-riscv64", "-snapshot"],
            "artifact_conflicts": [],
            "replay": {"libc": libc},
        }
        if manifest:
            base_manifest.update(manifest)
        base_summary = {"complete": True, "guest_status": [0], "errors": []}
        if summary:
            base_summary.update(summary)
        (directory / f"{arch}.log").write_text(log, encoding="utf-8")
        (directory / "manifest.json").write_text(json.dumps(base_manifest), encoding="utf-8")
        (directory / "summary.json").write_text(json.dumps(base_summary), encoding="utf-8")
        return directory

    def pipe_log(self, missing=None, extra=""):
        names = [
            "blocking_two_writer_atomicity",
            "nonblocking_insufficient_space_eagain_no_partial",
            "nonblocking_sufficient_space_full_write",
            "large_nonblocking_short_write",
            "resize_wakes_blocked_writer",
            "closed_reader_epipe",
        ]
        lines = [f"PIPE_ATOMICITY_PASS case={name}" for name in names if name != missing]
        lines.append("PIPE_ATOMICITY_ALL_PASS")
        return "\n".join(lines) + extra + "\n"

    def test_pipe_rejects_missing_assertion_and_accepts_large_eagain_alternative(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            good = self.evidence(root, log=self.pipe_log())
            probe_checks.verify_pipe("rv", good)
            alternative = self.evidence(
                root,
                log=self.pipe_log(missing="large_nonblocking_short_write").replace(
                    "PIPE_ATOMICITY_ALL_PASS", "PIPE_ATOMICITY_PASS case=large_nonblocking_eagain_allowed\nPIPE_ATOMICITY_ALL_PASS"
                ),
            )
            probe_checks.verify_pipe("rv", alternative)
            missing = self.evidence(root, log=self.pipe_log("closed_reader_epipe"))
            with self.assertRaisesRegex(RuntimeError, "missing pipe assertion"):
                probe_checks.verify_pipe("rv", missing)
            with self.assertRaisesRegex(RuntimeError, "ALL_PASS"):
                probe_checks.verify_pipe(
                    "rv",
                    self.evidence(
                        root,
                        log=self.pipe_log().replace("PIPE_ATOMICITY_ALL_PASS\n", ""),
                    ),
                )
            with self.assertRaisesRegex(RuntimeError, "SNAPSHOT=y"):
                probe_checks.verify_pipe(
                    "rv",
                    self.evidence(root, log=self.pipe_log(), manifest={"environment": {"SNAPSHOT": "n"}}),
                )
            with self.assertRaisesRegex(RuntimeError, "guest status"):
                probe_checks.verify_pipe(
                    "rv",
                    self.evidence(root, log=self.pipe_log(), summary={"guest_status": [1]}),
                )

    def test_unix_requires_both_libcs_and_passing_logs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            good = "PASS all abstract socket lifetime regressions\n"
            musl = self.evidence(root, libc="musl", log=good)
            glibc = self.evidence(root, libc="glibc", log=good)
            probe_checks.verify_unix("rv", [musl, glibc])
            with self.assertRaisesRegex(RuntimeError, "expected musl and glibc"):
                probe_checks.verify_unix("rv", [musl, musl])
            with self.assertRaisesRegex(RuntimeError, "reported FAIL"):
                bad = self.evidence(root, libc="glibc", log="FAIL: bad\n" + good)
                probe_checks.verify_unix("rv", [musl, bad])
            with self.assertRaisesRegex(RuntimeError, "missing abstract socket final assertion"):
                bad = self.evidence(root, libc="glibc", log="PASS one\n")
                probe_checks.verify_unix("rv", [musl, bad])

    def test_original_probe_assertions_and_retired_dedicated_paths(self):
        pipe_source = (ROOT / "tests/probes/pipe-atomicity.c").read_text(encoding="utf-8")
        for case in (
            "blocking_two_writer_atomicity",
            "nonblocking_insufficient_space_eagain_no_partial",
            "nonblocking_sufficient_space_full_write",
            "large_nonblocking_short_write",
            "resize_wakes_blocked_writer",
            "closed_reader_epipe",
            "PIPE_ATOMICITY_ALL_PASS",
        ):
            self.assertIn(case, pipe_source)
        unix_source = (ROOT / "tests/probes/unix_abstract_bind_regression.c").read_text(encoding="utf-8")
        self.assertIn("PASS all abstract socket lifetime regressions", unix_source)
        self.assertIn("exact close interleaving unproven", unix_source)
        run_contest = (ROOT / "scripts/run-contest.sh").read_text(encoding="utf-8")
        init = (ROOT / "src/init.sh").read_text(encoding="utf-8")
        self.assertNotIn("unix_abstract_bind", run_contest)
        self.assertNotIn("UNIX_ABSTRACT_BIND_GUEST_STATUS", init)
        self.assertNotIn("unix_abstract_bind", init)
        self.assertIn("probe", (ROOT / "scripts/test-pipe-atomicity.sh").read_text(encoding="utf-8"))
        self.assertIn("probe", (ROOT / "scripts/test-unix-abstract-bind.sh").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
