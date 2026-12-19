import json
import os
from pathlib import Path
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from scripts import full_run, guest_probe


class GuestProbeTest(unittest.TestCase):
    def test_script_is_frozen_and_checked(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            source = out / "my script"
            source.write_bytes(b'echo "$1"\n')
            probe = guest_probe.archive(source, out)
            source.unlink()
            self.assertEqual(guest_probe.prepare_probe(out, "la", "glibc", probe), [])
            self.assertEqual((out / "guest.sh").read_bytes(), b'echo "$1"\n')
            (out / "guest.sh").write_bytes(b"exit 0")
            with self.assertRaisesRegex(ValueError, "source changed"):
                guest_probe.prepare_probe(out, "la", "glibc", probe)

    def test_custom_cflags_are_archived_and_passed_verbatim(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            source = out / "probe.c"
            source.write_text("int main(void) { return 0; }\n")
            with self.assertRaises(ValueError):
                guest_probe.archive(source, out, [])
            with self.assertRaises(ValueError):
                guest_probe.archive(source, out, [""])
            probe = guest_probe.archive(
                source, out, ["-std=c11", "-Wall", "-Wextra", "-Werror"]
            )
            self.assertEqual(
                probe["cflags"], ["-std=c11", "-Wall", "-Wextra", "-Werror"]
            )
            commands = []

            class Result:
                returncode = 0

                def check_returncode(self):
                    return None

            def fake_run(command, cwd=None, stdout=None, stderr=None):
                commands.append(command)
                Path(cwd, "probe").write_bytes(b"binary")
                return Result()

            with patch.object(guest_probe.subprocess, "check_output", return_value="gcc\n"), \
                    patch.object(guest_probe.subprocess, "run", side_effect=fake_run):
                guest_probe.prepare_probe(out, "rv", "musl", probe)
            self.assertEqual(
                commands[0],
                [
                    "riscv64-linux-musl-gcc",
                    "-std=c11",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "probe.c",
                    "-o",
                    "probe",
                ],
            )
            invalid = dict(probe, cflags=[])
            with self.assertRaisesRegex(ValueError, "non-empty list"):
                guest_probe.prepare_probe(out, "rv", "musl", invalid)

    def test_failed_compile_retains_diagnostics(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            source = out / "broken.c"
            source.write_text("#error intentional_failure\n")
            probe = guest_probe.archive(source, out)
            with self.assertRaises(subprocess.CalledProcessError):
                guest_probe.prepare_probe(out, "rv", "musl", probe)
            build = json.loads((out / "compile.json").read_text())
            self.assertNotEqual(build["exit"], 0)
            self.assertIn("intentional_failure", (out / build["log"]).read_text())
            self.assertFalse((out / "guest.sh").exists())

    @patch.dict(os.environ)
    @patch.dict("sys.modules", guest_probe=guest_probe)
    def test_private_disk_payload(self):
        root = Path(__file__).resolve().parents[1]
        run = subprocess.run
        for arch, libc, name, machine in (
            ("rv", "musl", "pipe-atomicity.c", 243),
            ("rv", "glibc", "unix_abstract_bind_regression.c", 243),
            ("la", "musl", "pipe-atomicity.c", 258),
            ("la", "glibc", "unix_abstract_bind_regression.c", 258),
            ("rv", "musl", None, None),
        ):
            with self.subTest(arch=arch, libc=libc, name=name), tempfile.TemporaryDirectory() as tmp:
                out = Path(tmp)
                if name:
                    source = root / "tests/probes" / name
                else:
                    source = out / "script.sh"
                    source.write_text('echo "$1"\n')
                probe = guest_probe.archive(source, out)
                base = out / "base.img"
                with base.open("wb") as stream:
                    stream.truncate(17 << 20)
                run(["mkfs.vfat", "-F", "16", "--offset=2048", base, "16384"], check=True)
                original = base.read_bytes()

                def without_build(command, **kwargs):
                    if command[0] != "make":
                        return run(command, **kwargs)

                copy = full_run.shutil.copyfile
                with patch.object(subprocess, "run", without_build), \
                     patch.object(full_run.shutil, "copyfile", lambda src, dst: copy(base, dst)):
                    full_run.prepare_replay(out, arch, {"libc": libc, "cases": [], "probe": probe})
                self.assertEqual(base.read_bytes(), original)
                disk = os.environ["EXTRA_DISK"]

                def payload(file):
                    return subprocess.check_output(["mtype", "-i", f"{disk}@@1048576", f"::/{file}"])

                if not name:
                    self.assertEqual(payload("guest.sh"), source.read_bytes())
                    continue
                self.assertIn(b"/tmp/runner-disk/probe", payload("guest.sh"))
                data = payload("probe")
                self.assertEqual(data, (out / "probe").read_bytes())
                self.assertEqual(data[:4], b"\x7fELF")
                self.assertEqual(int.from_bytes(data[18:20], "little"), machine)
