import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
LOCK = ["sh", "scripts/task-lock.sh"]


class TaskLockTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(dir=ROOT)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = os.environ.copy()
        self.env.pop("XTEST_TASK", None)
        self.env.pop("XTEST_PARENT_RUN_ID", None)
        self.env["TEST_RESULTS_DIR"] = str(self.root / "results")
        (self.root / "scripts").mkdir()
        for name in (
            "Makefile",
            "scripts/task-lock.sh",
            "scripts/test.sh",
            "scripts/container.sh",
            "scripts/run-contest.sh",
            "scripts/run_evidence.py",
        ):
            shutil.copy(ROOT / name, self.root / name)

    def hold(self, env):
        process = subprocess.Popen(
            [*LOCK, "sh", "-c", 'echo "$XTEST_TASK"; read line'],
            cwd=self.root,
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
        )
        self.addCleanup(process.communicate)
        self.addCleanup(process.kill)
        token = process.stdout.readline().strip()
        self.assertTrue(token)
        return process, dict(env, XTEST_TASK=token)

    def busy(self, command, env):
        result = subprocess.run(
            command,
            cwd=self.root,
            env=env,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Worktree busy", result.stderr)

    def test_workers_outlive_parent_and_stale_token_cannot_join_next_task(self):
        parent, task = self.hold(self.env)
        worker, nested = self.hold(task)
        self.assertEqual(task, nested)
        parent.kill()
        parent.wait()
        for command in (
            ["make", "all"],
            ["sh", "scripts/test.sh", "rv"],
            ["bash", "scripts/run-contest.sh"],
            [*LOCK, "true"],
        ):
            self.busy(command, self.env)
        worker.kill()
        worker.wait()
        _, fresh = self.hold(task)
        self.assertNotEqual(task, fresh)
        self.busy([*LOCK, "true"], task)
        for command in ("sh scripts/task-lock.sh true", ". scripts/task-lock.sh"):
            self.busy(["sh", "-c", f"exec 9</dev/null; {command}"], task)

    def test_exec_and_source_modes_join_with_nested_token(self):
        _, task = self.hold(self.env)
        result = subprocess.run(
            [*LOCK, "sh", "-c", 'printf "%s" "$XTEST_TASK"'],
            cwd=self.root,
            env=task,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, task["XTEST_TASK"])
        script = (
            "set -eu\n"
            ". scripts/task-lock.sh\n"
            'printf "%s %s" "$XTEST_TASK" "$(cat target/.xtest-task)"\n'
        )
        result = subprocess.run(
            ["sh", "-c", script],
            cwd=self.root,
            env=task,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.split(), [task["XTEST_TASK"]] * 2)

    def test_container_prefix_rechecks_task_lock_inside_container(self):
        fake_bin = self.root / "bin"
        fake_bin.mkdir()
        docker = fake_bin / "docker"
        docker.write_text(
            "#!/bin/sh\n"
            'printf "%s\\n" "$@"\n'
        )
        docker.chmod(0o755)
        env = dict(
            self.env,
            PATH=f"{fake_bin}:{os.environ['PATH']}",
            XTEST_TASK="0" * 32,
        )
        result = subprocess.run(
            ["bash", "scripts/container.sh", "true"],
            cwd=self.root,
            env=env,
            capture_output=True,
            text=True,
            timeout=5,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        args = result.stdout.splitlines()
        index = args.index("starryos-dev:20260510")
        self.assertEqual(
            args[index + 1 : index + 5],
            ["sh", "scripts/task-lock.sh", "true"],
        )

    def test_parallel_all_without_git_or_host_tools(self):
        # Stand in for the toolchain and runner, retaining the actual goal graph.
        for name in (
            "runner/Cargo.toml",
            "runner/Cargo.lock",
            "runner/src/main.rs",
            "runner/contest.txt",
            "rust-toolchain.toml",
            "Cargo.lock",
            "vendor/axconfig-gen-0.2.1/Cargo.lock",
            "cargo/config.toml",
            "scripts/prepare-vendor.sh",
            "target/build-tools/bin/axconfig-gen",
        ):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        (self.root / "make").mkdir()
        (self.root / "make/Makefile").write_text(
            'build:\n\t@test "$$LTP_PROFILE" = contest && test "$$MODE" = debug\n'
            '\t@echo "$$XTEST_TASK" > ../starryos_$(ARCH)-qemu-virt.elf\n'
        )
        (self.root / "scripts/build-runner.sh").write_text(
            'set -eu\n. scripts/task-lock.sh\necho "$XTEST_TASK" > "$2"\n'
        )
        subprocess.run(
            ["make", "-j4", "all", "MODE=debug"],
            cwd=self.root,
            env=self.env,
            check=True,
            timeout=10,
        )
        tokens = {
            (self.root / name).read_text().strip()
            for name in (
                "kernel-rv",
                "kernel-la",
                "disk.img",
                "disk-la.img",
            )
        }
        self.assertEqual(len(tokens), 1)
        self.assertNotIn("", tokens)


if __name__ == "__main__":
    unittest.main()
