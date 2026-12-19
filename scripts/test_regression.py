from contextlib import redirect_stderr, redirect_stdout
import io
import os
from pathlib import Path
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from scripts import regression


class RegressionMappingTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name)
        self.probe = self.tmp / "probe.c"
        self.probe.write_text("int main(void) { return 0; }\n")

    def test_maps_legacy_commands_to_rust_lifecycle(self):
        binary = Path("/opt/xtest")
        cases = [
            (
                ["rv", "--input", "inc", "--patch", "p1", "--patch", "p2"],
                ["/opt/xtest", "full", "rv", "--input", "inc",
                 "--patch", "p1", "--patch", "p2"],
            ),
            (
                ["la", "--runner", "musl", "A.32", "x+1", "--patch", "p"],
                ["/opt/xtest", "run", "la", "--libc", "musl",
                 "--patch", "p", "A.32", "x+1"],
            ),
            (
                ["rv", "--guest", "glibc", "/tmp/probe.sh", "--input", "inc"],
                ["/opt/xtest", "probe", "rv", "--libc", "glibc",
                 "--input", "inc", "--guest", "/tmp/probe.sh"],
            ),
            (
                ["rv", "--probe", "musl", str(self.probe), "--patch", "p"],
                ["/opt/xtest", "probe", "rv", "--libc", "musl",
                 "--patch", "p", str(self.probe)],
            ),
        ]
        for argv, expected in cases:
            with self.subTest(argv=argv):
                args = regression.parse(argv)
                self.assertEqual(regression.command(args, binary), expected)

    def test_rejects_legacy_parser_errors_with_code_two(self):
        for argv in (
            ["bad"],
            ["rv", "--runner", "musl"],
            ["rv", "--runner", "bad", "case"],
            ["rv", "--guest", "bad", "script"],
            ["rv", "--probe", "musl", str(self.tmp / "missing.c")],
            ["rv", "--runner", "musl", "case", "--guest", "musl", "script"],
            ["rv", "--input", "inc", "--runner"],
        ):
            with self.subTest(argv=argv), redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as raised:
                    regression.parse(argv)
                self.assertEqual(raised.exception.code, 2)

    def test_builds_xtest_binary_only_when_missing_or_stale(self):
        root = self.tmp / "repo"
        source = root / "tools/xtest/src/main.rs"
        source.parent.mkdir(parents=True)
        for name in ("tools/xtest/Cargo.toml", "tools/xtest/Cargo.lock",
                     "tools/xtest/src/main.rs"):
            (root / name).write_text("fixture\n")
        binary = root / regression.BINARY
        calls = []

        def fake_build(command, cwd=None):
            calls.append((command, cwd))
            binary.parent.mkdir(parents=True, exist_ok=True)
            binary.write_text("binary\n")
            return SimpleNamespace(returncode=0)

        with patch.object(regression, "ROOT", root), \
                patch.object(regression.subprocess, "run", side_effect=fake_build):
            self.assertEqual(regression.xtest_binary(), binary)
            self.assertEqual(regression.xtest_binary(), binary)
            self.assertEqual(len(calls), 1)
            self.assertEqual(calls[0], (
                ["cargo", "+stable", "build", "--manifest-path", "tools/xtest/Cargo.toml",
                 "--locked", "--offline"],
                root,
            ))
            stamp = binary.stat().st_mtime + 10
            os.utime(source, (stamp, stamp))
            self.assertEqual(regression.xtest_binary(), binary)
            self.assertEqual(len(calls), 2)

    def test_relative_source_guest_and_patch_paths_resolve_before_chdir(self):
        args = SimpleNamespace(
            probe=["musl", "probe.c"], guest=None, patch=[Path("p.patch")]
        )
        resolved = regression.resolve_paths(args)
        self.assertEqual(resolved.probe[1], str(Path("probe.c").resolve()))
        self.assertEqual(resolved.patch, [Path("p.patch").resolve()])
        args = SimpleNamespace(
            probe=None, guest=["glibc", "run.sh"], patch=[]
        )
        resolved = regression.resolve_paths(args)
        self.assertEqual(resolved.guest[1], str(Path("run.sh").resolve()))

    def test_build_failure_propagates_cargo_exit_code(self):
        root = self.tmp / "repo"
        (root / "tools/xtest/src").mkdir(parents=True)
        (root / "tools/xtest/Cargo.toml").write_text("fixture\n")
        (root / "tools/xtest/src/main.rs").write_text("fixture\n")
        with patch.object(regression, "ROOT", root), \
                patch.object(regression.subprocess, "run",
                             return_value=SimpleNamespace(returncode=17)):
            with self.assertRaises(SystemExit) as raised:
                regression.xtest_binary()
            self.assertEqual(raised.exception.code, 17)

    def test_help_keeps_legacy_options(self):
        stdout = io.StringIO()
        with redirect_stdout(stdout), self.assertRaises(SystemExit) as raised:
            regression.parse(["--help"])
        self.assertEqual(raised.exception.code, 0)
        text = stdout.getvalue()
        for option in ("--patch", "--input", "--runner", "--guest", "--probe"):
            self.assertIn(option, text)


if __name__ == "__main__":
    unittest.main()
