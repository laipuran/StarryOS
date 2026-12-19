import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
LOCK = ["python3", "-B", "scripts/task_lock.py"]


class TaskLockTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=ROOT)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = os.environ.copy()
        self.env.pop("XTEST_TASK", None)
        self.env["TEST_RESULTS_DIR"] = str(self.root / "results")
        (self.root / "scripts").mkdir()
        for name in ("Makefile", "scripts/task_lock.py", "scripts/task-lock.sh",
                     "scripts/regression.py", "scripts/test.sh", "scripts/test-shards.sh",
                     "scripts/container.sh"):
            shutil.copy(ROOT / name, self.root / name)
        shutil.copy(ROOT / "scripts/run_evidence.py", self.root / "scripts/run_evidence.py")

    def hold(self, env):
        process = subprocess.Popen(
            [*LOCK, "sh", "-c", 'echo "$XTEST_TASK"; read line'],
            cwd=self.root, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
        )
        self.addCleanup(process.communicate)
        self.addCleanup(process.kill)
        token = process.stdout.readline().strip()
        self.assertTrue(token)
        return process, dict(env, XTEST_TASK=token)

    def busy(self, command, env):
        result = subprocess.run(command, cwd=self.root, env=env, capture_output=True,
                                text=True, timeout=5)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Worktree busy", result.stderr)

    def test_workers_outlive_parent_and_stale_token_cannot_join_next_task(self):
        parent, task = self.hold(self.env)
        worker, nested = self.hold(task)
        self.assertEqual(task, nested)
        parent.kill()
        parent.wait()
        for command in (["make", "all"], ["sh", "scripts/test.sh", "rv"],
                        ["bash", "scripts/test-shards.sh", "rv"],
                        ["python3", "-B", "scripts/regression.py", "--help"]):
            self.busy(command, self.env)
        worker.kill()
        worker.wait()
        _, fresh = self.hold(task)
        self.assertNotEqual(task, fresh)
        self.busy([*LOCK, "true"], task)

    def test_regression_wrapper_locks_and_delegates_with_nested_token(self):
        binary = self.root / "tools/xtest/target/debug/xtest"
        binary.parent.mkdir(parents=True)
        binary.write_text(
            "#!/usr/bin/env python3\n"
            "import json, os, sys\n"
            "print(json.dumps({'args': sys.argv[1:], 'task': os.environ.get('XTEST_TASK')}))\n"
            "raise SystemExit(int(os.environ.get('FAKE_XTEST_EXIT', '0')))\n"
        )
        binary.chmod(0o755)

        def wrapper(env, *args):
            return subprocess.run(
                ["python3", "-B", "scripts/regression.py", *args],
                cwd=self.root, env=env, capture_output=True, text=True, timeout=5,
            )

        result = wrapper(dict(self.env, FAKE_XTEST_EXIT="7"),
                         "rv", "--runner", "musl", "A", "B")
        self.assertEqual(result.returncode, 7, result.stderr)
        payload = json.loads(result.stdout)
        self.assertEqual(payload["args"], ["run", "rv", "--libc", "musl", "A", "B"])
        self.assertTrue(payload["task"])
        subprocess.run([*LOCK, "true"], cwd=self.root, env=self.env, check=True, timeout=5)

        _, task = self.hold(self.env)
        result = wrapper(task, "la", "--guest", "glibc", "/tmp/probe.sh")
        self.assertEqual(result.returncode, 0, result.stderr)
        payload = json.loads(result.stdout)
        self.assertEqual(payload["args"],
                         ["probe", "la", "--libc", "glibc", "--guest", "/tmp/probe.sh"])
        self.assertEqual(payload["task"], task["XTEST_TASK"])
        self.busy(["python3", "-B", "scripts/regression.py", "rv"], self.env)

    def test_shards_wrapper_joins_task_lock_when_delegating_to_xtest(self):
        xtest = self.root / "tools" / "xtest" / "target" / "debug" / "xtest"
        xtest.parent.mkdir(parents=True)
        xtest.write_text("""#!/usr/bin/env bash
set -euo pipefail
if [[ -z ${XTEST_PARENT_RUN_ID:-} ]]; then
    XTEST_PARENT_RUN_ID=test-parent exec python3 -B scripts/task_lock.py "$0" "$@"
fi
test -n "${XTEST_TASK:-}"
test "$(cat target/.xtest-task)" = "$XTEST_TASK"
echo "$XTEST_TASK"
""")
        xtest.chmod(0o755)
        _, task = self.hold(self.env)
        result = subprocess.check_output(
            ["bash", "scripts/test-shards.sh", "rv", "1"],
            cwd=self.root, env=task, text=True, timeout=5,
        )
        self.assertEqual(result.splitlines()[-1], task["XTEST_TASK"])

    def test_parallel_all_without_git_or_host_tools(self):
        # Stand in for the toolchain and runner, retaining the actual goal graph.
        for name in ("runner/Cargo.toml", "runner/Cargo.lock", "runner/src/main.rs",
                     "runner/contest.txt", "rust-toolchain.toml", "Cargo.lock",
                     "vendor/axconfig-gen-0.2.1/Cargo.lock", "cargo/config.toml",
                     "scripts/prepare-vendor.sh", "target/build-tools/bin/axconfig-gen"):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        (self.root / "make").mkdir()
        (self.root / "make/Makefile").write_text(
            'build:\n\t@test "$$LTP_PROFILE" = contest && test "$$MODE" = debug\n'
            '\t@echo "$$XTEST_TASK" > ../starryos_$(ARCH)-qemu-virt.elf\n')
        (self.root / "scripts/build-runner.sh").write_text(
            'set -eu\n. scripts/task-lock.sh\necho "$XTEST_TASK" > "$2"\n')
        subprocess.run(["make", "-j4", "all", "MODE=debug"], cwd=self.root,
                       env=self.env, check=True, timeout=10)
        tokens = {(self.root / name).read_text().strip()
                  for name in ("kernel-rv", "kernel-la", "disk.img", "disk-la.img")}
        self.assertEqual(len(tokens), 1)
        self.assertNotIn("", tokens)
