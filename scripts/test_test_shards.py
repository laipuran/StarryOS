import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import ExitStack
from pathlib import Path
from runpy import run_path
from unittest.mock import patch


SCRIPT = Path(__file__).with_name("test-shards.py")
SPEC = importlib.util.spec_from_file_location("test_shards", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
test_shards = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = test_shards
SPEC.loader.exec_module(test_shards)
full_run = run_path(str(SCRIPT.with_name("full_run.py")))
coverage = full_run["coverage"]


class FullRunTest(unittest.TestCase):
    def test_panic_keeps_trace_then_stops_silent_guest(self):
        command = ["timeout", "-k", "1s", "8s", "sh", "-c",
                   "echo 'Launching: qemu-system-riscv64'; "
                   "echo 'panicked at library/alloc/src/alloc.rs:437:13:'; "
                   "echo 'Backtrace: TaskStack::alloc'; sleep 30"]
        with tempfile.TemporaryFile() as raw, tempfile.TemporaryFile(mode="w+") as timeline:
            status, launches = full_run["capture"](command, raw, timeline)
            self.assertEqual(len(launches), 1)
            self.assertNotIn(status, (0, 124))
            raw.seek(0)
            self.assertIn(b"Backtrace: TaskStack::alloc", raw.read())

    def test_panic_report_is_bounded(self):
        result = self.check_log([
            "RUN LTP CASE a", "panicked at src/main.rs:4:1:",
            "memory allocation of 262144 bytes failed", "Backtrace:",
            *(["panicked at another.rs:1:1:"] * 100),
        ])
        self.assertEqual(sum("panicked at" in e for e in result["errors"]), 1)
        self.assertEqual(result["last_ltp_case"], "musl:a")
        self.assertEqual(result["first_panic"], {
            "line": 3, "location": "panicked at src/main.rs:4:1:",
            "next_line": "memory allocation of 262144 bytes failed",
        })

    def check_log(self, cases, bench="Unixbench PIPE test(lps): 12"):
        lines = [
            "#### OS COMP TEST GROUP START ltp-musl ####",
            *cases,
            "#### OS COMP TEST GROUP END ltp-musl ####",
            "#### OS COMP TEST GROUP START unixbench-musl ####",
            bench,
            "#### OS COMP TEST GROUP END unixbench-musl ####",
        ]
        return coverage(lines, {"musl": ["a", "b"]}, {"musl": ["PIPE"]})

    def test_nonzero_and_timeout_have_real_statuses(self):
        result = self.check_log([
            "RUN LTP CASE a", "\x1b[mFAIL LTP CASE a : 2",
            "RUN LTP CASE b", "TIMEOUT LTP CASE b: deadline observed",
            "FAIL LTP CASE b : 143",
        ])
        self.assertEqual(result["errors"], [])
        self.assertEqual(result["ltp"]["musl"]["timeouts"], 1)
        self.assertEqual(result["ltp"]["musl"]["nonzero"], 2)

    def test_group_end_does_not_prove_coverage(self):
        a = ["RUN LTP CASE a", "FAIL LTP CASE a : 0"]
        b = ["RUN LTP CASE b", "FAIL LTP CASE b : 0"]
        for cases in (b + a, a + a, a + b[:1], a + a[1:] + b, a[:1] + b + a[1:],
                      a + b + ["LTP runner stopped; remaining cases and groups were not run."]):
            with self.subTest(cases=cases):
                self.assertTrue(self.check_log(cases)["errors"])
        self.assertTrue(self.check_log(a + b, bench="")["errors"])


try:
    import run_evidence
except ImportError:  # imported as a package in unit tests
    from scripts import run_evidence


class InternalOperationTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.tmp = Path(directory.name)
        self.root = self.tmp / "repo"
        self.out = self.tmp / "results"
        (self.root / "testdata").mkdir(parents=True)
        self.out.mkdir()
        for arch in test_shards.ARCHES:
            (self.root / "testdata" / f"sdcard-{arch}.img").write_bytes(
                f"{arch} image".encode()
            )

    def manifest(self):
        return json.loads((self.out / "manifest.json").read_text(encoding="utf-8"))

    def write_manifest(self, value):
        (self.out / "manifest.json").write_text(
            json.dumps(value, indent=2) + "\n", encoding="utf-8"
        )

    def internal_main(self, argv, **patches):
        stdout = io.StringIO()
        stderr = io.StringIO()
        with (
            patch.object(sys, "argv", ["test-shards.py", *argv]),
            patch.object(sys, "stdout", stdout),
            patch.object(sys, "stderr", stderr),
            patch.object(test_shards, "ROOT", self.root),
            patch.object(test_shards, "INTERNAL_RESULTS_DIR", self.out),
        ):
            with ExitStack() as stack:
                for name, value in patches.items():
                    stack.enter_context(patch.object(test_shards, name, value))
                status = test_shards.main()
        return status, stdout.getvalue(), stderr.getvalue()

    def test_listing_outputs_only_json_for_one_or_two_arches(self):
        calls = []

        def files(image, directory):
            arch = image.name.removeprefix("sdcard-").removesuffix(".img")
            calls.append((arch, directory))
            return [f"{arch}:{directory.lstrip('/')}"]

        with patch.object(test_shards, "image_files", files):
            status, stdout, stderr = self.internal_main(["--listing", "la", "rv"])
        self.assertEqual(status, 0)
        self.assertEqual(stderr, "")
        self.assertEqual(stdout.count("\n"), 1)
        data = json.loads(stdout)
        self.assertEqual(list(data), ["la", "rv"])
        for arch in ("la", "rv"):
            self.assertEqual(
                set(data[arch]),
                {
                    "/musl",
                    "/musl/ltp/testcases/bin",
                    "/glibc",
                    "/glibc/ltp/testcases/bin",
                },
            )
            for directory, names in data[arch].items():
                self.assertEqual(names, [f"{arch}:{directory.lstrip('/')}"])
        self.assertEqual(
            calls,
            [
                (arch, directory)
                for arch in ("la", "rv")
                for directory in (
                    "/musl",
                    "/musl/ltp/testcases/bin",
                    "/glibc",
                    "/glibc/ltp/testcases/bin",
                )
            ],
        )

        with patch.object(test_shards, "image_files", files):
            status, stdout, _ = self.internal_main(["--listing", "rv"])
        self.assertEqual(status, 0)
        self.assertEqual(json.loads(stdout), {"rv": data["rv"]})

    def test_internal_arguments_strictly_reject_bad_arches(self):
        cases = [
            ["--listing"],
            ["--listing", "all"],
            ["--listing", "rv", "bad"],
            ["--listing", "rv", "rv"],
            ["--listing", "rv", "la", "extra"],
            ["--build"],
            ["--build", "all"],
            ["--build", "rv", "bad"],
            ["--build", "rv", "la", "extra"],
            ["--finish", "rv"],
        ]
        for argv in cases:
            with self.subTest(argv=argv):
                with (
                    patch.object(test_shards, "image_listing") as listing,
                    patch.object(test_shards, "build_from_manifest") as build,
                    patch.object(test_shards, "finish_from_manifest") as finish,
                    patch.object(test_shards, "image_files") as files,
                ):
                    status, stdout, stderr = self.internal_main(argv)
                    self.assertEqual(status, 2)
                    self.assertEqual(stdout, "")
                    self.assertTrue(stderr)
                    listing.assert_not_called()
                    build.assert_not_called()
                    finish.assert_not_called()
                    files.assert_not_called()

    def test_build_verifies_progressively_writes_manifest_and_rejects_repeat(self):
        self.write_manifest(
            {
                "source_tree": "tree",
                "requests": [],
                "environment": {"MEM": "2G", "SMP": "3"},
                "builds": {},
                "source_checks": {},
            }
        )
        phases = []
        snapshots = []
        builds = []
        env = {"PATH": "/usr/bin:/bin", "MEM": "2G", "SMP": "3"}

        def check_source(manifest, root, out, phase):
            phases.append((phase, root, out))
            manifest.setdefault("source_checks", {})[phase] = "verified"
            return "verified"

        def build_kernel(arch, memory, cpus, log_root):
            snapshots.append(self.manifest())
            builds.append((arch, memory, cpus, log_root))
            kernel = log_root / f"kernel-{arch}.elf"
            kernel.write_bytes(f"{arch} kernel".encode())
            return kernel

        with (
            patch.dict(test_shards.os.environ, env, clear=True),
            patch.object(run_evidence, "check_source", check_source),
            patch.object(run_evidence, "first_line", return_value="QEMU test"),
            patch.object(test_shards, "build_kernel", build_kernel),
        ):
            status, stdout, stderr = self.internal_main(["--build", "rv", "la"])
        self.assertEqual(status, 0, stderr)
        self.assertIn("rv kernel:", stdout)
        self.assertEqual(phases, [
            ("before_build", self.root, self.out),
            ("after_build_rv", self.root, self.out),
            ("after_build_la", self.root, self.out),
        ])
        self.assertEqual(
            [(arch, memory, cpus, out) for arch, memory, cpus, out in builds],
            [("rv", "2G", "3", self.out), ("la", "2G", "3", self.out)],
        )
        self.assertEqual(snapshots[0]["source_checks"], {"before_build": "verified"})
        self.assertEqual(snapshots[0]["builds"], {})
        self.assertEqual(list(snapshots[1]["builds"]), ["rv"])
        self.assertEqual(
            snapshots[1]["source_checks"],
            {"before_build": "verified", "after_build_rv": "verified"},
        )
        manifest = self.manifest()
        self.assertEqual(list(manifest["builds"]), ["rv", "la"])
        for arch in ("rv", "la"):
            build = manifest["builds"][arch]
            kernel = self.out / f"kernel-{arch}.elf"
            self.assertEqual(
                build["command"],
                [
                    "make",
                    "--no-print-directory",
                    "MEM=2G",
                    "SMP=3",
                    "TEST_ONLY=",
                    f"test-kernel-{arch}",
                ],
            )
            self.assertEqual(build["elf"], str(kernel))
            self.assertEqual(build["elf_sha256"], run_evidence.sha256(kernel))
            self.assertEqual(
                build["image_sha256"],
                run_evidence.sha256(
                    self.root / "testdata" / f"sdcard-{arch}.img"
                ),
            )
            self.assertEqual(build["qemu_version"], "QEMU test")

        before = self.manifest()
        with (
            patch.dict(test_shards.os.environ, env, clear=True),
            patch.object(run_evidence, "check_source") as check,
            patch.object(test_shards, "build_kernel") as build,
        ):
            status, stdout, stderr = self.internal_main(["--build", "rv"])
        self.assertEqual(status, 2)
        self.assertIn("duplicate build", stderr)
        check.assert_not_called()
        build.assert_not_called()
        self.assertEqual(self.manifest(), before)

    def test_build_rejects_source_conflict_before_and_after_build(self):
        for phase_to_conflict in ("before_build", "after_build_rv"):
            with self.subTest(phase=phase_to_conflict):
                self.write_manifest(
                    {
                        "source_tree": "tree",
                        "requests": [],
                        "environment": {},
                        "builds": {},
                        "source_checks": {},
                    }
                )
                phases = []
                built = []

                def check_source(manifest, root, out, phase):
                    phases.append(phase)
                    status = "conflict" if phase == phase_to_conflict else "verified"
                    manifest.setdefault("source_checks", {})[phase] = status
                    if status == "conflict":
                        manifest["source_conflict"] = True
                    return status

                def build_kernel(arch, memory, cpus, log_root):
                    built.append(arch)
                    kernel = log_root / f"kernel-{arch}.elf"
                    kernel.write_bytes(arch.encode())
                    return kernel

                env = {"PATH": "/usr/bin:/bin", "MEM": "1G", "SMP": "1"}
                with (
                    patch.dict(test_shards.os.environ, env, clear=True),
                    patch.object(run_evidence, "check_source", check_source),
                    patch.object(run_evidence, "first_line", return_value="QEMU"),
                    patch.object(test_shards, "build_kernel", build_kernel),
                ):
                    status, _, stderr = self.internal_main(["--build", "rv", "la"])
                self.assertEqual(status, 2)
                self.assertIn("Source conflict", stderr)
                manifest = self.manifest()
                self.assertTrue(manifest["source_conflict"])
                if phase_to_conflict == "before_build":
                    self.assertEqual(built, [])
                    self.assertEqual(manifest["builds"], {})
                    self.assertEqual(phases, ["before_build"])
                else:
                    self.assertEqual(built, ["rv"])
                    self.assertEqual(list(manifest["builds"]), ["rv"])
                    self.assertEqual(phases, ["before_build", "after_build_rv"])

    def finish_manifest(self, conflict_phase=None):
        kernels = {}
        builds = {}
        for arch in ("rv", "la"):
            kernel = self.out / f"kernel-{arch}.elf"
            kernel.write_bytes(f"{arch} kernel".encode())
            kernels[arch] = kernel
            image = self.root / "testdata" / f"sdcard-{arch}.img"
            builds[arch] = {
                "elf": str(kernel),
                "elf_sha256": run_evidence.sha256(kernel),
                "image_sha256": run_evidence.sha256(image),
            }
        self.write_manifest(
            {
                "source_tree": "tree",
                "requests": [],
                "environment": {},
                "builds": builds,
                "source_checks": {},
            }
        )
        phases = []

        def check_source(manifest, root, out, phase):
            phases.append(phase)
            status = "conflict" if phase == conflict_phase else "verified"
            manifest.setdefault("source_checks", {})[phase] = status
            if status == "conflict":
                manifest["source_conflict"] = True
            return status

        return kernels, phases, check_source

    def test_finish_checks_source_image_and_kernel_then_reports_conflicts(self):
        keys, phases, check_source = self.finish_manifest()
        env = {"PATH": "/usr/bin:/bin"}
        with (
            patch.dict(test_shards.os.environ, env, clear=True),
            patch.object(run_evidence, "check_source", check_source),
        ):
            status, stdout, stderr = self.internal_main(["--finish"])
        self.assertEqual(status, 0, stderr)
        self.assertEqual(stdout, "")
        self.assertEqual(phases, ["end"])
        manifest = self.manifest()
        self.assertEqual(manifest["artifact_conflicts"], [])
        self.assertEqual(manifest["source_checks"]["end"], "verified")
        self.assertFalse(manifest.get("source_conflict", False))

        for arch in ("rv", "la"):
            keys[arch].write_bytes(f"changed {arch}".encode())
            (self.root / "testdata" / f"sdcard-{arch}.img").write_bytes(b"changed")
        with (
            patch.dict(test_shards.os.environ, env, clear=True),
            patch.object(run_evidence, "check_source", check_source),
        ):
            status, _, stderr = self.internal_main(["--finish"])
        self.assertEqual(status, 2, stderr)
        self.assertEqual(self.manifest()["artifact_conflicts"], ["rv", "la"])

    def test_finish_reports_source_conflict_and_missing_manifest(self):
        _, phases, check_source = self.finish_manifest("end")
        env = {"PATH": "/usr/bin:/bin"}
        with (
            patch.dict(test_shards.os.environ, env, clear=True),
            patch.object(run_evidence, "check_source", check_source),
        ):
            status, _, _ = self.internal_main(["--finish"])
        self.assertEqual(status, 2)
        self.assertEqual(phases, ["end"])
        manifest = self.manifest()
        self.assertTrue(manifest["source_conflict"])
        self.assertEqual(manifest["artifact_conflicts"], [])

        (self.out / "manifest.json").unlink()
        with patch.dict(test_shards.os.environ, env, clear=True):
            status, stdout, stderr = self.internal_main(["--finish"])
        self.assertEqual(status, 2)
        self.assertEqual(stdout, "")
        self.assertTrue(stderr)
    def test_listing_reports_missing_image_and_reader_errors(self):
        (self.root / "testdata" / "sdcard-rv.img").unlink()
        status, stdout, stderr = self.internal_main(["--listing", "rv"])
        self.assertEqual(status, 2)
        self.assertEqual(stdout, "")
        self.assertIn("Missing test image", stderr)

        (self.root / "testdata" / "sdcard-rv.img").write_bytes(b"rv image")
        with patch.object(
            test_shards, "image_files", side_effect=RuntimeError("debugfs failed")
        ):
            status, stdout, stderr = self.internal_main(["--listing", "rv"])
        self.assertEqual(status, 2)
        self.assertEqual(stdout, "")
        self.assertIn("debugfs failed", stderr)

    def test_rejects_retired_scheduler_cli_without_running_operations(self):
        for argv in (
            ["rv", "1"],
            ["all", "8", "ltp:musl:open10"],
            ["--full", "rv", "rev", "tag"],
            ["--resume-from", "old/results.csv"],
        ):
            with self.subTest(argv=argv):
                with (
                    patch.object(test_shards, "image_listing") as listing,
                    patch.object(test_shards, "build_from_manifest") as build,
                    patch.object(test_shards, "finish_from_manifest") as finish,
                ):
                    status, stdout, stderr = self.internal_main(argv)
                self.assertEqual(status, 2)
                self.assertEqual(stdout, "")
                self.assertIn("Usage:", stderr)
                listing.assert_not_called()
                build.assert_not_called()
                finish.assert_not_called()




class WrapperTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        scripts = self.root / "scripts"
        scripts.mkdir()
        for name in ("test-shards.sh", "task-lock.sh", "task_lock.py"):
            shutil.copy2(SCRIPT.with_name(name), scripts / name)
        self.capture = self.root / "capture.json"
        self.install_fake_xtest()

    def install_fake_xtest(self):
        binary = self.root / "tools" / "xtest" / "target" / "debug" / "xtest"
        binary.parent.mkdir(parents=True, exist_ok=True)
        binary.write_text(
            f"""#!{sys.executable}
import json, os, sys
keys = [
    "MEM", "SMP", "SNAPSHOT", "TEST_TIMEOUT", "TEST_LTP_TIMEOUT",
    "TEST_MIN_MEM_GIB", "TEST_BATCH_SIZE", "TEST_CPU_AFFINITY",
]
with open({str(self.capture)!r}, "w", encoding="utf-8") as output:
    json.dump({{
        "cwd": os.getcwd(),
        "args": sys.argv[1:],
        "env": {{key: os.environ.get(key) for key in keys}},
        "task": os.environ.get("XTEST_TASK"),
    }}, output)
""",
            encoding="utf-8",
        )
        binary.chmod(0o755)
        return binary

    def install_fake_cargo(self):
        fake_bin = self.root / "bin"
        fake_bin.mkdir()
        cargo_capture = self.root / "cargo.json"
        cargo = fake_bin / "cargo"
        cargo.write_text(
            f"""#!{sys.executable}
import json, os, sys
with open({str(cargo_capture)!r}, "w", encoding="utf-8") as output:
    json.dump({{"cwd": os.getcwd(), "args": sys.argv[1:]}}, output)
os.makedirs("tools/xtest/target/debug", exist_ok=True)
path = "tools/xtest/target/debug/xtest"
with open(path, "w", encoding="utf-8") as output:
    output.write({f"#!{sys.executable}\nimport json, os\njson.dump({{'args': __import__('sys').argv[1:]}}, open({str(self.capture)!r}, 'w'))\n"!r})
os.chmod(path, 0o755)
""",
            encoding="utf-8",
        )
        cargo.chmod(0o755)
        return fake_bin, cargo_capture

    def wrapper_env(self, **overrides):
        env = os.environ.copy()
        for name in (
            "XTEST_TASK",
            "XTEST_PARENT_RUN_ID",
            "TEST_RESUME_FROM",
            "MEM",
            "SMP",
            "SNAPSHOT",
            "TEST_TIMEOUT",
            "TEST_LTP_TIMEOUT",
            "TEST_MIN_MEM_GIB",
            "TEST_BATCH_SIZE",
            "TEST_CPU_AFFINITY",
        ):
            env.pop(name, None)
        env["TEST_RESULTS_DIR"] = "results"
        env.update(overrides)
        return env

    def run_wrapper(self, args, env=None, cwd=None):
        if self.capture.exists():
            self.capture.unlink()
        return subprocess.run(
            ["bash", str(self.root / "scripts" / "test-shards.sh"), *args],
            cwd=cwd or self.root,
            env=env or self.wrapper_env(),
            capture_output=True,
            text=True,
            timeout=10,
        )

    def captured(self):
        self.assertTrue(self.capture.is_file())
        return json.loads(self.capture.read_text(encoding="utf-8"))

    def test_scan_maps_arch_jobs_inputs_selectors_env_and_repository_cwd(self):
        nested = self.root / "nested"
        nested.mkdir()
        env = self.wrapper_env(
            MEM="2G",
            SMP="3",
            SNAPSHOT="n",
            TEST_TIMEOUT="91",
            TEST_LTP_TIMEOUT="7",
            TEST_MIN_MEM_GIB="1.5",
            TEST_BATCH_SIZE="5",
            TEST_CPU_AFFINITY="",
        )
        result = self.run_wrapper(
            [
                "--input",
                "extra/a",
                "--input",
                "extra/b",
                "la",
                "3",
                "musl:basic_testcode.sh",
                "ltp:musl:open10",
            ],
            env=env,
            cwd=nested,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        data = self.captured()
        results_root = str((self.root / "results").resolve())
        self.assertEqual(data["cwd"], str(self.root))
        self.assertEqual(
            data["args"],
            [
                "scan",
                "la",
                "-j",
                "3",
                "--results-dir",
                results_root,
                "--input",
                "extra/a",
                "--input",
                "extra/b",
                "--",
                "musl:basic_testcode.sh",
                "ltp:musl:open10",
            ],
        )
        self.assertEqual(
            data["env"],
            {
                "MEM": "2G",
                "SMP": "3",
                "SNAPSHOT": "n",
                "TEST_TIMEOUT": "91",
                "TEST_LTP_TIMEOUT": "7",
                "TEST_MIN_MEM_GIB": "1.5",
                "TEST_BATCH_SIZE": "5",
                "TEST_CPU_AFFINITY": "",
            },
        )
        self.assertTrue(data["task"])

        result = self.run_wrapper(["rv", "1"], env=env, cwd=nested)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            self.captured()["args"],
            ["scan", "rv", "-j", "1", "--results-dir", results_root],
        )

    def test_resume_maps_arch_jobs_and_same_results_root_without_selectors(self):
        previous = self.root / "results" / "old"
        previous.mkdir(parents=True)
        csv_path = previous / "results.csv"
        csv_path.write_text(
            "arch,selector,status,log\n", encoding="utf-8"
        )
        env = self.wrapper_env(TEST_RESUME_FROM=str(csv_path))
        result = self.run_wrapper(
            ["--input", "extra/a", "all", "2"], env=env, cwd=self.root / "scripts"
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        data = self.captured()
        self.assertEqual(data["cwd"], str(self.root))
        self.assertEqual(
            data["args"],
            [
                "resume",
                str(csv_path.resolve()),
                "--arch",
                "all",
                "-j",
                "2",
                "--results-dir",
                str((self.root / "results").resolve()),
                "--input",
                "extra/a",
            ],
        )

    def test_resume_rejects_selectors_missing_or_outside_root(self):
        previous = self.root / "results" / "old"
        previous.mkdir(parents=True)
        csv_path = previous / "results.csv"
        csv_path.write_text(
            "arch,selector,status,log\n", encoding="utf-8"
        )
        env = self.wrapper_env(TEST_RESUME_FROM=str(csv_path))
        result = self.run_wrapper(
            ["rv", "1", "ltp:musl:open10"], env=env
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("cannot be combined with selectors", result.stderr)
        self.assertFalse(self.capture.exists())

        env = self.wrapper_env(
            TEST_RESUME_FROM=str(self.root / "results" / "missing.csv")
        )
        result = self.run_wrapper(["rv", "1"], env=env)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Expected an existing results file", result.stderr)
        self.assertFalse(self.capture.exists())

        with tempfile.TemporaryDirectory() as outside:
            outside_csv = Path(outside) / "results.csv"
            outside_csv.write_text(
                "arch,selector,status,log\n", encoding="utf-8"
            )
            env = self.wrapper_env(TEST_RESUME_FROM=str(outside_csv))
            result = self.run_wrapper(["rv", "1"], env=env)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Expected an existing results file", result.stderr)
            self.assertFalse(self.capture.exists())

    def check_built_from_repository_root(self, cargo_capture, result):
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            json.loads(cargo_capture.read_text(encoding="utf-8")),
            {
                "cwd": str(self.root),
                "args": [
                    "+stable",
                    "build",
                    "--manifest-path",
                    "tools/xtest/Cargo.toml",
                    "--locked",
                    "--offline",
                ],
            },
        )
        self.assertEqual(
            self.captured()["args"][0:3],
            ["scan", "rv", "-j"],
        )

    def test_wrapper_builds_missing_host_binary_from_repository_root(self):
        binary = self.root / "tools" / "xtest" / "target" / "debug" / "xtest"
        binary.unlink()
        fake_bin, cargo_capture = self.install_fake_cargo()
        env = self.wrapper_env(PATH=f"{fake_bin}:{os.environ['PATH']}")
        result = self.run_wrapper(["rv", "2"], env=env)
        self.check_built_from_repository_root(cargo_capture, result)

    def test_wrapper_rebuilds_stale_host_binary(self):
        binary = self.root / "tools" / "xtest" / "target" / "debug" / "xtest"
        source = self.root / "tools" / "xtest" / "src" / "main.rs"
        source.parent.mkdir(parents=True)
        source.write_text("fn main() {}\n", encoding="utf-8")
        os.utime(binary, (1000, 1000))
        os.utime(source, (2000, 2000))
        fake_bin, cargo_capture = self.install_fake_cargo()
        env = self.wrapper_env(PATH=f"{fake_bin}:{os.environ['PATH']}")
        result = self.run_wrapper(["rv", "2"], env=env)
        self.check_built_from_repository_root(cargo_capture, result)


if __name__ == "__main__":
    unittest.main()
