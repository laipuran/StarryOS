from contextlib import redirect_stderr, redirect_stdout
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from scripts import probe_prepare


def git(root, *args):
    subprocess.run(["git", *args], cwd=root, check=True, capture_output=True)


class ProbePrepareTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.repo = self.tmp / "repo"
        (self.repo / "scripts").mkdir(parents=True)
        (self.repo / "testdata").mkdir()
        (self.repo / "scripts/container.sh").write_text("#!/usr/bin/env bash\necho fake\n")
        (self.repo / "scripts/full_run.py").write_text("")
        (self.repo / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "test"\n')
        (self.repo / "probe.c").write_text('int main(void) { return 0; }\n')
        (self.repo / "tracked.txt").write_text("base\n")
        (self.repo / ".gitignore").write_text("*.img\n")
        (self.repo / "testdata/sdcard-rv.img").write_bytes(b"fake rv image")
        git(self.repo, "init", "-q")
        git(self.repo, "config", "user.email", "xtest@example.invalid")
        git(self.repo, "config", "user.name", "xtest")
        git(self.repo, "add", ".")
        git(self.repo, "commit", "-q", "-m", "fixture")

    def args(self, **overrides):
        values = {
            "arch": "rv",
            "libc": "musl",
            "source": self.repo / "probe.c",
            "input": [],
            "patch": [],
            "guest": False,
        }
        values.update(overrides)
        return SimpleNamespace(**values)

    def test_prepare_archives_probe_and_verifies_source_snapshot(self):
        added = self.repo / "added-input.txt"
        added.write_text("included\n")
        out = self.tmp / "full-rv-probe"
        out.mkdir()
        with patch.object(probe_prepare, "ROOT", self.repo), \
                patch.dict(os.environ, {"XTEST_PARENT_RUN_ID": "task-1"}):
            root, revision = probe_prepare.prepare(
                self.args(input=["added-input.txt"]), out
            )
        self.assertEqual(root, self.repo)
        inputs = json.loads((out / "inputs.json").read_text())
        self.assertEqual(inputs["source_checks"]["prepared"], "verified")
        self.assertEqual(inputs["revision"], revision)
        self.assertEqual(inputs["parent_run_id"], "task-1")
        self.assertEqual(inputs["included"], ["added-input.txt"])
        self.assertEqual(inputs["untracked"], ["added-input.txt"])
        self.assertIn("source_tree", inputs)
        self.assertEqual((out / "source.ls-tree").read_bytes(),
                         probe_prepare.git("ls-tree", "-rz", inputs["source_tree"], cwd=self.repo))
        self.assertEqual(inputs["replay"]["libc"], "musl")
        self.assertEqual(inputs["replay"]["cases"], [])
        probe = inputs["replay"]["probe"]
        self.assertEqual(probe["source"], str((self.repo / "probe.c").resolve()))
        self.assertEqual(probe["file"], "probe.c")
        self.assertEqual(probe["sha256"], hashlib.sha256((self.repo / "probe.c").read_bytes()).hexdigest())
        self.assertEqual((out / "probe.c").read_bytes(), (self.repo / "probe.c").read_bytes())
        self.assertFalse((out / "guest.sh").exists())
        image = (self.repo / "testdata/sdcard-rv.img").read_bytes()
        self.assertEqual(inputs["image_sha256"], hashlib.sha256(image).hexdigest())

    def test_prepare_guest_keeps_script_mode_even_for_c_suffix(self):
        out = self.tmp / "full-rv-guest"
        out.mkdir()
        with patch.object(probe_prepare, "ROOT", self.repo):
            probe_prepare.prepare(self.args(guest=True), out)
        inputs = json.loads((out / "inputs.json").read_text())
        self.assertEqual(inputs["replay"], {"libc": "musl", "cases": []})
        self.assertNotIn("probe", inputs["replay"])
        self.assertEqual((out / "guest.sh").read_bytes(), (self.repo / "probe.c").read_bytes())
        self.assertEqual(inputs["guest_sha256"], hashlib.sha256((out / "guest.sh").read_bytes()).hexdigest())

    def test_prepare_patch_uses_detached_worktree_and_records_inputs(self):
        patch_file = self.tmp / "candidate.patch"
        data = b"--- a/tracked.txt\n+++ b/tracked.txt\n@@ -1 +1 @@\n-base\n+patched\n"
        patch_file.write_bytes(data)
        out = self.tmp / "full-rv-patch"
        out.mkdir()
        with patch.object(probe_prepare, "ROOT", self.repo):
            root, revision = probe_prepare.prepare(self.args(patch=[patch_file]), out)
        worktree = self.tmp / "starryos-full-rv-patch"
        self.assertEqual(root, worktree)
        self.assertEqual((worktree / "tracked.txt").read_text(), "patched\n")
        inputs = json.loads((out / "inputs.json").read_text())
        self.assertEqual(inputs["worktree"], str(worktree))
        self.assertEqual(inputs["revision"], revision)
        self.assertEqual(inputs["patches"], [{
            "source": str(patch_file.resolve()),
            "file": "candidate-0.patch",
            "sha256": hashlib.sha256(data).hexdigest(),
        }])
        self.assertEqual((out / "candidate-0.patch").read_bytes(), data)
        self.assertTrue((worktree / "testdata/sdcard-rv.img").is_file())
        self.assertEqual(inputs["source_checks"]["prepared"], "verified")

    def test_run_launches_full_run_in_container_and_records_container(self):
        out = self.tmp / "full-rv-launch"
        out.mkdir()
        captured = []

        def fake_exec(program, argv):
            captured.append((program, argv))

        env = {"MEM": "2G", "SMP": "3", "FULL_TIMEOUT": "42",
               "HOSTFWD_PORT": "5555", "XTEST_PARENT_RUN_ID": "task-9"}
        stdout = io.StringIO()
        with patch.object(probe_prepare, "ROOT", self.repo), \
                patch.object(probe_prepare, "make_out", return_value=out), \
                patch.object(probe_prepare, "container_image", return_value="starryos-dev:test"), \
                patch.object(probe_prepare, "container_id", return_value="sha256:" + "a" * 64), \
                patch.object(probe_prepare.os, "chdir"), \
                patch.object(probe_prepare.os, "execvp", side_effect=fake_exec), \
                patch.dict(os.environ, env), redirect_stdout(stdout):
            probe_prepare.run(self.args())
            self.assertEqual(os.environ["CONTAINER_TEST_RESULTS_DIR"], str(out))
        self.assertEqual(len(captured), 1)
        program, argv = captured[0]
        self.assertEqual(program, "bash")
        self.assertEqual(argv[:4], ["bash", "scripts/container.sh", "env", "RUSTUP_AUTO_INSTALL=0"])
        self.assertIn("RUSTUP_TOOLCHAIN=test", argv)
        self.assertIn("SNAPSHOT=y", argv)
        self.assertIn("FULL_TIMEOUT=42", argv)
        self.assertIn("HOSTFWD_PORT=5555", argv)
        self.assertIn("MEM=2G", argv)
        self.assertIn("SMP=3", argv)
        self.assertEqual(argv[-7:-4], ["python3", "-B", "scripts/full_run.py"])
        self.assertEqual(argv[-4], "--run")
        self.assertEqual(argv[-3], "rv")
        self.assertEqual(argv[-1], "starryos-dev:test")
        self.assertIn(f"Evidence: {out}", stdout.getvalue())
        inputs = json.loads((out / "inputs.json").read_text())
        self.assertEqual(inputs["container_id"], "sha256:" + "a" * 64)

    def test_prepare_records_custom_cflags_for_archived_probe(self):
        out = self.tmp / "full-rv-cflags"
        out.mkdir()
        args = self.args()
        args.cflag = ["-std=c11", "-Wall", "-Werror"]
        with patch.object(probe_prepare, "ROOT", self.repo):
            probe_prepare.prepare(args, out)
        inputs = json.loads((out / "inputs.json").read_text())
        self.assertEqual(
            inputs["replay"]["probe"]["cflags"],
            ["-std=c11", "-Wall", "-Werror"],
        )

    def test_missing_source_is_parser_error(self):
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
            probe_prepare.main(["rv", "--libc", "musl", str(self.tmp / "missing.c")])
        self.assertEqual(raised.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
