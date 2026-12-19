"""Check archived probe evidence and original custom assertion markers."""

import json
import re
import sys
from pathlib import Path


ANSI = re.compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]")
PIPE_REQUIRED = (
    "blocking_two_writer_atomicity",
    "nonblocking_insufficient_space_eagain_no_partial",
    "nonblocking_sufficient_space_full_write",
    "resize_wakes_blocked_writer",
    "closed_reader_epipe",
)


def fail(message):
    raise RuntimeError(message)


def load(evidence, arch):
    directory = Path(evidence)
    try:
        manifest = json.loads((directory / "manifest.json").read_text(encoding="utf-8"))
        summary = json.loads((directory / "summary.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        fail(f"cannot read probe manifest/summary in {directory}: {error}")
    if manifest.get("arch") != arch:
        fail(f"probe architecture is {manifest.get('arch')!r}, expected {arch}")
    if manifest.get("environment", {}).get("SNAPSHOT") != "y":
        fail("probe evidence does not record SNAPSHOT=y")
    if manifest.get("launch_check") != "passed":
        fail(f"probe launch check failed: {manifest.get('launch_check')!r}")
    if "-snapshot" not in manifest.get("qemu_command", []):
        fail("probe QEMU command is missing -snapshot")
    if manifest.get("artifact_conflicts"):
        fail(f"probe artifact conflicts: {manifest['artifact_conflicts']}")
    if summary.get("complete") is not True:
        fail(f"probe summary is incomplete: {summary.get('errors')}")
    if summary.get("guest_status") != [0]:
        fail(f"probe guest status is {summary.get('guest_status')!r}, expected [0]")
    if summary.get("errors"):
        fail(f"probe summary errors: {summary['errors']}")
    log = directory / f"{arch}.log"
    try:
        text = log.read_text(encoding="utf-8", errors="replace")
    except OSError as error:
        fail(f"cannot read probe log {log}: {error}")
    return manifest, ANSI.sub("", text)


def verify_pipe(arch, evidence):
    _, text = load(evidence, arch)
    if "PIPE_ATOMICITY_FAIL " in text:
        fail("pipe probe reported PIPE_ATOMICITY_FAIL")
    if "FAIL:" in text:
        fail("pipe probe reported FAIL")
    for case in PIPE_REQUIRED:
        if f"PIPE_ATOMICITY_PASS case={case}" not in text:
            fail(f"missing pipe assertion result: {case}")
    if (
        "PIPE_ATOMICITY_PASS case=large_nonblocking_short_write" not in text
        and "PIPE_ATOMICITY_PASS case=large_nonblocking_eagain_allowed" not in text
    ):
        fail("missing pipe large nonblocking assertion result")
    if "PIPE_ATOMICITY_ALL_PASS" not in text:
        fail("pipe probe did not report PIPE_ATOMICITY_ALL_PASS")


def verify_unix(arch, evidences):
    libcs = set()
    for evidence in evidences:
        manifest, text = load(evidence, arch)
        libc = manifest.get("replay", {}).get("libc")
        if libc not in ("musl", "glibc"):
            fail(f"unexpected probe libc in {evidence}: {libc!r}")
        libcs.add(libc)
        if "FAIL:" in text:
            fail(f"abstract socket probe reported FAIL in {evidence}")
        if "PASS all abstract socket lifetime regressions" not in text:
            fail(f"missing abstract socket final assertion in {evidence}")
    if libcs != {"musl", "glibc"}:
        fail(f"expected musl and glibc probe evidence, got {sorted(libcs)}")


def main(argv):
    if len(argv) < 4:
        print("usage: probe_checks.py pipe <arch> <evidence> | unix <arch> <evidence>...", file=sys.stderr)
        return 2
    kind, arch, *evidences = argv[1:]
    try:
        if kind == "pipe":
            if len(evidences) != 1:
                fail("pipe expects exactly one evidence directory")
            verify_pipe(arch, evidences[0])
        elif kind == "unix":
            verify_unix(arch, evidences)
        else:
            fail(f"unknown probe check kind: {kind}")
    except RuntimeError as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
