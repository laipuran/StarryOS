import hashlib
import io
import json
import os
from contextlib import redirect_stdout
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import full_run
import run_evidence as evidence


class EvidenceTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "repo"
        self.out = Path(tmp.name) / "results"
        self.root.mkdir()
        self.out.mkdir()

    def test_binary_input_and_build_boundary_conflict(self):
        root, out = self.root, self.out
        evidence.git("init", "-q", cwd=root)
        evidence.git("read-tree", "--empty", cwd=root)
        base = evidence.git("write-tree", cwd=root).decode().strip()
        index = (root / ".git/index").read_bytes()
        source = root / "src/new file"
        source.parent.mkdir()
        source.write_bytes(b"\0first")
        tree, diff = evidence.snapshot(root, base, ["src"], out)
        self.assertIn(b"GIT binary patch", diff)
        self.assertEqual((root / ".git/index").read_bytes(), index)
        manifest = evidence.save_source(root, out, tree, diff)
        self.assertEqual(evidence.check_source(manifest, root, out, "prepared"), "verified")
        stable = dict(manifest, source_checks=manifest["source_checks"].copy())
        evidence.check_source(stable, root, out, "end")
        self.assertTrue(stable["source_verified"])
        source.write_bytes(b"\0other")
        other, _ = evidence.snapshot(root, base, ["src"], out)
        self.assertNotEqual(tree, other)
        self.assertEqual(evidence.check_source(manifest, root, out, "after_build"), "conflict")
        source.write_bytes(b"\0first")
        evidence.check_source(manifest, root, out, "end")
        self.assertTrue(manifest["source_conflict"])
        self.assertFalse(manifest["source_verified"])
        (root / "omitted").touch()
        self.assertEqual(evidence.source_status(root, out, tree), "untracked")

    def init_repo(self):
        root = self.root
        evidence.git("init", "-q", cwd=root)
        evidence.git("config", "user.email", "xtest@example.invalid", cwd=root)
        evidence.git("config", "user.name", "xtest", cwd=root)
        (root / "tracked.txt").write_text("base\n")
        (root / ".gitignore").write_text("*.img\n")
        evidence.git("add", "tracked.txt", ".gitignore", cwd=root)
        evidence.git("commit", "-q", "-m", "fixture", cwd=root)

    def test_local_git_exclude_metadata_skips_ignored_but_rejects_new_files(self):
        root, out = self.root, self.out
        self.init_repo()
        exclude = evidence.git_path(root, "info/exclude")
        exclude.parent.mkdir(parents=True, exist_ok=True)
        exclude.write_bytes(b"scripts/__pycache__/\nlocal-ignored/\n")
        (root / "scripts/__pycache__").mkdir(parents=True)
        (root / "scripts/__pycache__/cache.pyc").write_bytes(b"cache")
        (root / "local-ignored").mkdir()
        (root / "local-ignored/file.txt").write_text("ignored\n")
        tree, patch = evidence.snapshot(root, "HEAD", [], out)
        self.assertEqual((out / "git-exclude").read_bytes(), exclude.read_bytes())
        manifest = evidence.save_source(root, out, tree, patch)
        self.assertNotIn(b"__pycache__", patch)
        self.assertNotIn(b"local-ignored", patch)
        self.assertNotIn(b"__pycache__", (out / "source.ls-tree").read_bytes())
        self.assertEqual(evidence.check_source(manifest, root, out, "prepared"), "verified")
        (root / "normal-new.txt").write_text("new\n")
        self.assertEqual(evidence.source_status(root, out, tree), "untracked")
        self.assertEqual(evidence.check_source(manifest, root, out, "end"), "conflict")

    def test_missing_local_exclude_records_empty_metadata(self):
        root, out = self.root, self.out
        self.init_repo()
        exclude = evidence.git_path(root, "info/exclude")
        if exclude.exists():
            exclude.unlink()
        tree, patch = evidence.snapshot(root, "HEAD", [], out)
        self.assertEqual((out / "git-exclude").read_bytes(), b"")
        manifest = evidence.save_source(root, out, tree, patch)
        self.assertEqual(evidence.check_source(manifest, root, out, "prepared"), "verified")
        (root / "normal-new.txt").write_text("new\n")
        self.assertEqual(evidence.source_status(root, out, tree), "untracked")
        self.assertEqual(evidence.check_source(manifest, root, out, "after_build"), "conflict")

    def test_legacy_evidence_without_git_exclude_keeps_untracked_rules(self):
        root, out = self.root, self.out
        self.init_repo()
        exclude = evidence.git_path(root, "info/exclude")
        exclude.parent.mkdir(parents=True, exist_ok=True)
        exclude.write_bytes(b"ignored-local.txt\n")
        (root / "ignored-local.txt").write_text("ignored locally\n")
        tree, patch = evidence.snapshot(root, "HEAD", [], out)
        manifest = evidence.save_source(root, out, tree, patch)
        (out / "git-exclude").unlink()
        self.assertEqual(evidence.source_status(root, out, tree), "untracked")
        (root / "ignored-local.txt").unlink()
        self.assertEqual(evidence.check_source(manifest, root, out, "prepared"), "verified")
        (root / "normal-new.txt").write_text("new\n")
        self.assertEqual(evidence.source_status(root, out, tree), "untracked")
        self.assertEqual(evidence.check_source(manifest, root, out, "end"), "conflict")

    def test_full_keeps_unstarted_libc_on_build_failure(self):
        (self.out / "inputs.json").write_text("{}")
        cases = {"musl": ["a", "b"], "glibc": ["a.sh", "z"]}
        env = dict(FULL_TIMEOUT="30", MEM="1G", SMP="1", SNAPSHOT="y",
                   HOSTFWD_PORT="5555", RUSTUP_TOOLCHAIN="test")
        with patch.dict(os.environ, env, clear=True), patch.object(full_run, "benchmark_names", return_value=["PIPE"]), \
                patch.object(full_run, "capture", return_value=(2, [])):
            self.assertEqual(full_run.run_full("rv", "rev", "tag", "disk", cases, self.out), 1)
        manifest = json.loads((self.out / "manifest.json").read_text())
        self.assertEqual(manifest["expected"], cases)
        self.assertEqual(manifest["profile"], "full")
        self.assertIsNone(manifest["contest_manifest_sha256"])
        self.assertFalse(manifest["timing_exclusive"])
        self.assertIsNone(manifest["image_sha256"])
        self.assertIsNone(manifest["container_id"])
        self.assertFalse(manifest["source_verified"])

    def test_contest_profile_reads_validated_worktree_manifest(self):
        manifest_path = self.root / "runner" / "contest.txt"
        manifest_path.parent.mkdir()
        manifest_path.write_bytes(b"alpha\nbeta\n")
        env = {k: v for k, v in os.environ.items() if k != "LTP_PROFILE"}
        env["LTP_PROFILE"] = "contest"
        with patch.object(full_run, "ROOT", self.root), patch.dict(os.environ, env, clear=True):
            self.assertEqual(
                full_run.discover_cases("rv"),
                {"musl": ["alpha", "beta"], "glibc": ["alpha", "beta"]},
            )
            self.assertEqual(
                full_run.discover_cases("la"),
                {"musl": ["alpha", "beta"], "glibc": ["alpha", "beta"]},
            )
        for bad in [b"", b"beta\nalpha\n", b"alpha\nalpha\n", b"alpha",
                    b"alpha\r\nbeta\r\n", b"alpha\n\n", b"\n"]:
            manifest_path.write_bytes(bad)
            with self.subTest(bad=bad), patch.object(full_run, "ROOT", self.root), \
                    patch.dict(os.environ, env, clear=True):
                with self.assertRaises(ValueError):
                    full_run.discover_cases("rv")

        manifest_path.write_bytes(b"beta\nalpha\n")
        with patch.object(full_run, "ROOT", self.root), \
                patch.dict(os.environ, {}, clear=True), \
                patch.object(evidence, "image_files",
                             side_effect=lambda image, directory: [f"{image.name}:{directory}"]) as files:
            self.assertEqual(
                full_run.discover_cases("rv"),
                {
                    "musl": ["sdcard-rv.img:/musl/ltp/testcases/bin"],
                    "glibc": ["sdcard-rv.img:/glibc/ltp/testcases/bin"],
                },
            )
        self.assertEqual(files.call_count, 2)

    def test_plan_cli_uses_contest_profile_manifest(self):
        manifest_path = self.root / "runner" / "contest.txt"
        manifest_path.parent.mkdir()
        manifest_path.write_bytes(b"alpha\nbeta\n")
        stdout = io.StringIO()
        with patch.object(full_run, "ROOT", self.root), \
                patch.dict(os.environ, {"LTP_PROFILE": "contest"}, clear=True), \
                redirect_stdout(stdout):
            self.assertEqual(full_run.run_cli(["full_run.py", "--plan", "la"]), 0)
        self.assertEqual(
            json.loads(stdout.getvalue()),
            {"musl": ["alpha", "beta"], "glibc": ["alpha", "beta"]},
        )

    def test_full_contest_manifest_records_profile_digest_cases_and_environment(self):
        manifest_bytes = b"alpha\nbeta\n"
        manifest_path = self.root / "runner" / "contest.txt"
        manifest_path.parent.mkdir()
        manifest_path.write_bytes(manifest_bytes)
        cases = {"musl": ["alpha", "beta"], "glibc": ["alpha", "beta"]}
        (self.out / "inputs.json").write_text(json.dumps({
            "profile": "full",
            "timing_exclusive": True,
        }))
        env = dict(FULL_TIMEOUT="30", MEM="1G", SMP="1", SNAPSHOT="y",
                   HOSTFWD_PORT="5555", RUSTUP_TOOLCHAIN="test", LTP_PROFILE="contest")
        captured = []

        def capture(command, raw, timeline, stalls, env=None):
            captured.append((command, env))
            return 2, []

        with patch.object(full_run, "ROOT", self.root), patch.dict(os.environ, env, clear=True), \
                patch.object(full_run, "benchmark_names", return_value=["PIPE"]) as benchmark, \
                patch.object(full_run, "capture", side_effect=capture):
            self.assertEqual(full_run.run_full("rv", "rev", "tag", "disk", cases, self.out), 1)
        manifest = json.loads((self.out / "manifest.json").read_text())
        self.assertEqual(manifest["profile"], "contest")
        self.assertEqual(
            manifest["contest_manifest_sha256"],
            hashlib.sha256(manifest_bytes).hexdigest(),
        )
        self.assertEqual(manifest["expected"], cases)
        self.assertTrue(manifest["timing_exclusive"])
        self.assertEqual(manifest["environment"]["LTP_PROFILE"], "contest")
        self.assertEqual(
            [call.args for call in benchmark.call_args_list],
            [("disk", "musl"), ("disk", "glibc")],
        )
        command, child_env = captured[0]
        self.assertEqual(command[:4], ["timeout", "-k", "20s", "30s"])
        self.assertEqual(
            command[4:],
            ["env", "LTP_PROFILE=contest", "sh", "scripts/test.sh", "rv"],
        )
        self.assertEqual(child_env["LTP_PROFILE"], "contest")

    def test_replay_missing_cases_are_checked_against_contest_manifest(self):
        manifest_path = self.root / "runner" / "contest.txt"
        manifest_path.parent.mkdir()
        manifest_path.write_bytes(b"alpha\n")
        out = self.out / "replay"
        out.mkdir()
        (out / "inputs.json").write_text(json.dumps({
            "replay": {"libc": "musl", "cases": ["outside"]},
        }))
        env = dict(FULL_TIMEOUT="30", MEM="1G", SMP="1", SNAPSHOT="y",
                   HOSTFWD_PORT="5555", RUSTUP_TOOLCHAIN="test", LTP_PROFILE="contest")
        with patch.object(full_run, "ROOT", self.root), patch.dict(os.environ, env, clear=True), \
                patch.object(full_run, "capture") as capture, \
                self.assertRaisesRegex(ValueError, "Unknown LTP cases"):
            full_run.run_full(
                "rv", "rev", "tag", "disk",
                {"musl": ["alpha"], "glibc": ["alpha"]}, out,
            )
        capture.assert_not_called()

    def test_launch_and_end_use_actual_files(self):
        elf, disk, image = [self.root / name for name in ("kernel.elf", "replay.img", "test.img")]
        for path in (elf, disk, image):
            path.write_bytes(path.name.encode())
        evidence.write_manifest(self.out, {"image": str(image), "image_sha256": evidence.sha256(image)})
        args = ["qemu-system-loongarch64", "-kernel", str(elf),
                "-drive", f"file={self.root}/vda.img,id=vfat", "-drive", f"file={disk},id=x1",
                "-drive", f"file={image},id=x0"]
        with patch.dict(os.environ, EXTRA_DISK=str(disk)), \
                patch("subprocess.check_output", side_effect=[b"runner", "QEMU version 9\n"]):
            full_run.record_launch(self.out, args, None)
        elf.write_bytes(b"replacement")
        manifest = full_run.finish_manifest(self.out)
        self.assertEqual(manifest["artifact_conflicts"], ["elf"])
        self.assertEqual(manifest["elf_sha256"], hashlib.sha256(b"kernel.elf").hexdigest())
        self.assertEqual(manifest["runner_sha256"], hashlib.sha256(b"runner").hexdigest())
        self.assertEqual(manifest["extra_disk_sha256"], evidence.sha256(disk))
        self.assertEqual(manifest["qemu_version"], "QEMU version 9")
        self.assertFalse(manifest["source_verified"])

    def test_unmounted_runner_is_not_replaced_by_fixture(self):
        evidence.write_manifest(self.out, {"image": "root.img"})
        args = ["qemu-system-loongarch64", "-kernel", "kernel.elf",
                "-drive", "file=vda.img,id=vfat", "-drive", "file=root.img,id=x0"]
        with patch.dict(os.environ, EXTRA_DISK="runner.img"), \
                patch("run_evidence.first_line", return_value="QEMU version 9"):
            full_run.record_launch(self.out, args, None)
        manifest = json.loads((self.out / "manifest.json").read_text())
        self.assertIsNone(manifest["extra_disk"])
        self.assertIsNone(manifest["runner_sha256"])

    def test_failed_build_keeps_order_and_unknowns(self):
        cases = ["b", "a.sh", "b"]
        inputs = {"replay": {"libc": "glibc", "cases": cases}}
        (self.out / "inputs.json").write_text(json.dumps(inputs))
        env = dict(FULL_TIMEOUT="30", MEM="1G", SMP="1", SNAPSHOT="y",
                   HOSTFWD_PORT="5555", RUSTUP_TOOLCHAIN="test")
        with patch.dict(os.environ, env), patch.object(full_run, "prepare_replay",
                                                      side_effect=RuntimeError("build")), \
                self.assertRaisesRegex(RuntimeError, "build"):
            full_run.run_full("la", "rev", "tag", "disk", {"glibc": ["a.sh", "b"]}, self.out)
        manifest = json.loads((self.out / "manifest.json").read_text())
        self.assertEqual(manifest["expected"], {"glibc": cases})
        self.assertEqual(manifest["mode"], "runner")
        self.assertIsNone(manifest["elf_sha256"])
        self.assertEqual(manifest["source_checks"]["end"], "unknown")

    def test_full_cli_has_dedicated_plan_and_run_entries(self):
        cases = {"musl": ["a"], "glibc": ["b"]}
        stdout = io.StringIO()
        with patch.object(full_run, "discover_cases", return_value=cases), \
                redirect_stdout(stdout):
            self.assertEqual(full_run.run_cli(["full_run.py", "--plan", "rv"]), 0)
        self.assertEqual(json.loads(stdout.getvalue()), cases)
        self.assertEqual(full_run.run_cli(["full_run.py", "--plan", "bad"]), 2)

        env = dict(os.environ)
        env.pop("HOSTFWD_PORT", None)
        with patch.dict(os.environ, env, clear=True), \
                patch.object(full_run, "discover_cases", return_value=cases), \
                patch.object(full_run, "run_full", return_value=0) as run:
            self.assertEqual(
                full_run.run_cli(["full_run.py", "--run", "la", "rev", "tag"]), 0
            )
            self.assertTrue(os.environ["HOSTFWD_PORT"].isdigit())
        self.assertEqual(run.call_args.args[0], "la")
        self.assertEqual(run.call_args.args[1], "rev")
        self.assertEqual(run.call_args.args[2], "tag")
        self.assertEqual(run.call_args.args[3], Path("testdata/sdcard-la.img"))
        self.assertEqual(run.call_args.args[4], cases)

    def test_run_full_refuses_existing_launch_manifest(self):
        (self.out / "manifest.json").write_text("{}")
        with self.assertRaisesRegex(ValueError, "already launched"):
            full_run.run_full("rv", "rev", "tag", "disk", {"musl": ["a"], "glibc": ["b"]}, self.out)


if __name__ == "__main__":
    unittest.main()
