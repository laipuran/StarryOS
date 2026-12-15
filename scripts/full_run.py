"""Capture one default guest run and check coverage independently of scoring."""

import json
import os
import re
import shlex
import subprocess
import time
from pathlib import Path


ANSI = re.compile(r"\x1b\[[0-9;]*m")
GROUP = re.compile(r"#### OS COMP TEST GROUP (START|END) ((?:ltp|unixbench)-\w+) ####")
CASE = re.compile(r"(RUN|FAIL|TIMEOUT) LTP CASE (\S+?)(?:: (.+)| : ([0-9]{1,3}))?")
BENCH = re.compile(r"Unixbench (\w+) test\([^)]+\):\s*\d+(?:\.\d+)?")
LOAD = {"rv": (0x80200000, 0x80200000), "la": (0x200040, 0x200000)}
QEMU = {"rv": "qemu-system-riscv64", "la": "qemu-system-loongarch64"}


def benchmark_names(image, libc):
    script = subprocess.check_output(
        ["debugfs", "-R", f"cat /{libc}/unixbench_testcode.sh", image],
        text=True, stderr=subprocess.PIPE,
    )
    return re.findall(r'^[^#\n]*?print "Unixbench (\w+) test\(', script, re.MULTILINE)


def check_launch(line, arch, image):
    args = shlex.split(line)[1:]
    if not args or args[0] != QEMU[arch] or "-snapshot" not in args:
        return "missing expected QEMU or snapshot"
    if not any(arg.startswith(f"file={image},") for arg in args):
        return "unexpected test image"
    if args.count("-kernel") != 1 or args[-1] == "-kernel":
        return "missing unique -kernel argument"
    elf = Path(args[args.index("-kernel") + 1])
    if elf.suffix != ".elf" or not elf.is_file() or any(elf.parent.glob("*.bin")):
        return "missing ELF or raw kernel present"
    headers = subprocess.check_output(
        ["readelf", "-hlW", elf], text=True, env={**os.environ, "LC_ALL": "C"}
    )
    entry = re.search(r"Entry point address:\s*(0x\w+)", headers)
    load = re.search(r"LOAD\s+\S+\s+\S+\s+(0x\w+)", headers)
    if not entry or not load or (int(entry[1], 16), int(load[1], 16)) != LOAD[arch]:
        return "unexpected ELF entry or physical load address"
    return None


def coverage(lines, cases, benchmarks):
    groups = [f"{kind}-{libc}" for kind in ("ltp", "unixbench") for libc in cases]
    boundaries = [(action, group) for group in groups for action in ("START", "END")]
    stats = {name: {"expected": len(names), "started": 0, "statuses": 0,
                    "nonzero": 0, "timeouts": 0} for name, names in cases.items()}
    measured = {name: [] for name in benchmarks}
    errors = []
    active = pending = last_group = last_case = None
    timed_out = False
    boundary = 0
    for number, raw in enumerate(lines, 1):
        line = ANSI.sub("", raw).strip()
        if "TEST GROUP START " in line:
            last_group = line.partition("TEST GROUP START ")[2].split(" ")[0]
        if "LTP runner stopped" in line or "panicked at" in line or "LTP runner:" in line:
            errors.append(f"line {number}: {line[:200]}")
        if match := GROUP.fullmatch(line):
            action, name = match.groups()
            if boundary >= len(boundaries) or boundaries[boundary] != (action, name):
                errors.append(f"line {number}: unexpected {action} {name}")
            boundary += 1
            active = name if action == "START" else None
            continue
        if match := BENCH.fullmatch(line):
            if active and active.startswith("unixbench-"):
                measured[active.removeprefix("unixbench-")].append(match[1])
            continue
        match = CASE.fullmatch(line)
        if not match:
            if line.startswith(("RUN LTP CASE ", "FAIL LTP CASE ", "TIMEOUT LTP CASE ")):
                errors.append(f"line {number}: malformed LTP marker")
            continue
        action, name, detail, status = match.groups()
        libc = (active or "").removeprefix("ltp-")
        if libc not in cases:
            errors.append(f"line {number}: case outside LTP")
            continue
        counts = stats[libc]
        if action == "RUN":
            last_case = f"{libc}:{name}"
            index = counts["started"]
            expected = cases[libc][index] if index < len(cases[libc]) else None
            if pending or name != expected or status is not None or detail:
                errors.append(f"line {number}: start {name}, expected {expected}, pending {pending}")
            counts["started"] += 1
            pending, timed_out = (libc, name), False
        elif pending != (libc, name):
            errors.append(f"line {number}: unmatched {action} {name}")
        elif action == "TIMEOUT":
            if timed_out or not detail:
                errors.append(f"line {number}: repeated or invalid timeout {name}")
            timed_out = True
            counts["timeouts"] += 1
        elif status is None or int(status) > 255:
            errors.append(f"line {number}: invalid status for {name}")
        else:
            counts["statuses"] += 1
            counts["nonzero"] += int(status) != 0
            pending = None
    if pending:
        errors.append(f"missing status: {pending}")
    if boundary != len(boundaries):
        errors.append("incomplete group boundaries")
    for libc, counts in stats.items():
        if not counts["expected"] or counts["statuses"] != counts["expected"]:
            errors.append(f"incomplete LTP: {libc}")
        if not benchmarks[libc] or measured[libc] != benchmarks[libc]:
            errors.append(f"missing or out-of-order UnixBench measurements: {libc}")
    return {
        "last_group": last_group, "last_ltp_case": last_case,
        "ltp": stats, "unixbench": measured, "errors": errors, "assertions": "not evaluated",
    }


def run_full(arch, revision, container, image, cases):
    out = Path("/test-results")
    timeout = int(os.environ["FULL_TIMEOUT"])
    if timeout <= 0:
        raise ValueError("FULL_TIMEOUT must be positive")
    command = ["timeout", "-k", "20s", f"{timeout}s", "sh", "scripts/test.sh", arch]
    manifest = {
        "revision": revision, "patch": "combined.patch", "container": container,
        "arch": arch, "image": str(image), "command": command,
        "environment": {k: os.environ[k] for k in (
            "MEM", "SMP", "SNAPSHOT", "HOSTFWD_PORT", "RUSTUP_TOOLCHAIN"
        )},
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    benchmarks = {libc: benchmark_names(image, libc) for libc in cases}
    if not all(cases.values()) or not all(benchmarks.values()):
        raise ValueError("missing LTP or UnixBench reference data")
    log = out / f"{arch}.log"
    launches = []
    started = time.monotonic()
    with log.open("xb") as raw, (out / f"{arch}-timeline.log").open("x") as timeline:
        with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as proc:
            for data in proc.stdout:
                raw.write(data)
                line = data.decode(errors="replace").strip()
                if line.startswith("Launching:"):
                    launches.append(line)
                if any(key in line for key in (
                    "Launching:", "TEST GROUP", "LTP CASE", "LTP runner", "panicked at",
                )):
                    print(f"{time.monotonic() - started:.3f} {line}", file=timeline, flush=True)
                    raw.flush()
                    if "LTP CASE" not in line:
                        print(line, flush=True)
    with log.open(errors="replace") as stream:
        summary = coverage(stream, cases, benchmarks)
    summary["host_exit"] = proc.returncode
    if len(launches) != 1:
        summary["errors"].append(f"expected one QEMU launch, found {len(launches)}")
    else:
        try:
            error = check_launch(launches[0], arch, image)
        except (ValueError, OSError, subprocess.CalledProcessError) as exc:
            error = f"cannot verify kernel: {exc}"
        if error:
            summary["errors"].append(error)
    summary["complete"] = not summary["errors"] and proc.returncode == 0
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"complete={summary['complete']} host_exit={proc.returncode} {summary['errors'][:3]}")
    return 0 if summary["complete"] else 1
