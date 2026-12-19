"""Capture one default guest run and check coverage independently of scoring."""

import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import threading
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
ARCHES = ("rv", "la")
LIBCS = ("musl", "glibc")
LTP_DIR = "/ltp/testcases/bin"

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


def check_launch(args, arch, image, snapshot=True):
    if not args or args[0] != QEMU[arch] or ("-snapshot" in args) != snapshot:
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
    groups = [f"ltp-{libc}" for libc in cases] + [f"unixbench-{libc}" for libc in benchmarks]
    boundaries = [(action, group) for group in groups for action in ("START", "END")]
    stats = {name: {"expected": len(names), "started": 0, "statuses": 0,
                    "nonzero": 0, "timeouts": 0} for name, names in cases.items()}
    measured = {name: [] for name in benchmarks}
    errors = []
    active = pending = last_group = last_case = None
    timed_out = False
    first_panic = None
    boundary = 0
    for number, raw in enumerate(lines, 1):
        line = ANSI.sub("", raw).strip()
        if "TEST GROUP START " in line:
            last_group = line.partition("TEST GROUP START ")[2].split(" ")[0]
        if line.startswith("panicked at "):
            if first_panic is None:
                errors.append(f"line {number}: {line[:200]}")
                first_panic = {"line": number, "location": line[:200]}
            continue
        if first_panic and number == first_panic["line"] + 1 and line and line != "Backtrace:":
            # Rust prints the allocation error on the line after the source location.
            first_panic["next_line"] = line[:300]
        if "LTP runner stopped" in line or "LTP runner:" in line:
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
        if libc in benchmarks and (not benchmarks[libc] or measured[libc] != benchmarks[libc]):
            errors.append(f"missing or out-of-order UnixBench measurements: {libc}")
    return {
        "last_group": last_group, "last_ltp_case": last_case, "first_panic": first_panic,
        "ltp": stats, "unixbench": measured, "errors": errors, "assertions": "not evaluated",
    }


def capture(command, raw, timeline, diagnostics=None, env=None):
    launches = []
    started = time.monotonic()
    stop = None
    deadline = None

    def report_stall(case):
        # Host time can advance faster than the guest clock. Report, never skip a case.
        message = f"{case}: no status after 60 host seconds"
        print(f"{time.monotonic() - started:.3f} {message}", file=timeline, flush=True)
        print(message, flush=True)
        if diagnostics is not None:
            diagnostics.append(message)

    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env) as proc:
        try:
            for data in proc.stdout:
                raw.write(data)
                line = data.decode(errors="replace").strip()
                if line.startswith("Launching:"):
                    launches.append(line)
                clean = ANSI.sub("", line).strip()
                panic = clean.startswith("panicked at ")
                if clean.startswith(("RUN LTP CASE ", "FAIL LTP CASE ")):
                    if deadline:
                        deadline.cancel()
                        deadline.join()
                        deadline = None
                    if clean.startswith("RUN "):
                        deadline = threading.Timer(60, report_stall, [clean])
                        deadline.start()
                if panic and launches and stop is None:
                    # Keep reading the backtrace even if the guest falls silent.
                    # GNU timeout forwards TERM to its own command group.
                    stop = threading.Timer(2, proc.terminate)
                    stop.start()
                elif panic and stop is not None:
                    continue
                if panic or any(key in line for key in (
                    "Launching:", "TEST GROUP", "LTP CASE", "LTP runner",
                )):
                    print(f"{time.monotonic() - started:.3f} {line}", file=timeline, flush=True)
                    raw.flush()
                    if "LTP CASE" not in line:
                        print(line, flush=True)
            proc.wait()
        finally:
            if deadline:
                deadline.cancel()
                deadline.join()
            if stop is not None:
                stop.cancel()
                stop.join()
    return proc.returncode, launches


def prepare_probe(out, arch, libc, probe):
    source = out / probe["file"]
    if hashlib.sha256(source.read_bytes()).hexdigest() != probe["sha256"]:
        raise ValueError("archived probe source changed")
    if source.name == "guest.sh":
        return []
    cflags = probe.get("cflags", ["-std=gnu11", "-O2", "-static", "-pthread"])
    if (
        not isinstance(cflags, list)
        or not cflags
        or any(not isinstance(flag, str) or not flag for flag in cflags)
    ):
        raise ValueError("probe cflags must be a non-empty list of strings")

    target = {"rv": "riscv64", "la": "loongarch64"}[arch]
    abi = {"musl": "musl", "glibc": "gnu"}[libc]
    compiler = f"{target}-linux-{abi}-gcc"
    binary = out / "probe"
    command = [compiler, *cflags, source.name, "-o", binary.name]
    build = {"arch": arch, "libc": libc, "command": command, "log": "compile.log"}
    try:
        build["version"] = subprocess.check_output(
            [compiler, "--version"], text=True
        ).strip()
        with (out / "compile.log").open("wb") as log:
            result = subprocess.run(
                command, cwd=out, stdout=log, stderr=subprocess.STDOUT
            )
        build["exit"] = result.returncode
        result.check_returncode()
        build["binary_sha256"] = hashlib.sha256(binary.read_bytes()).hexdigest()
    except (OSError, subprocess.CalledProcessError) as exc:
        build["error"] = str(exc)
        raise
    finally:
        (out / "compile.json").write_text(json.dumps(build, indent=2) + "\n")

    (out / "guest.sh").write_text('exec /tmp/runner-disk/probe "$1"\n')
    return [binary]


def prepare_replay(out, arch, replay):
    libc = replay["libc"]
    script = out / "guest.sh"
    files = [script]
    if "probe" in replay:
        files.extend(prepare_probe(out, arch, libc, replay["probe"]))
    disk = out / "replay.img"
    source = f"target/runner/{arch}/disk.img"
    subprocess.run(["make", source], check=True)
    shutil.copyfile(source, disk)
    if replay["cases"]:
        # Each directory contains one case so the runner's sort preserves request order.
        script.write_text(f"""set -e
echo '#### OS COMP TEST GROUP START ltp-{libc} ####'
i=0
for name in {shlex.join(replay["cases"])}; do
    i=$((i+1))
    root=/tmp/replay-$i
    /musl/busybox mkdir "$root" "$root/ltp" "$root/ltp/testcases" "$root/ltp/testcases/bin"
    /musl/busybox ln -s "/{libc}/ltp/testcases/bin/$name" "$root/ltp/testcases/bin/$name"
    cd "$root"
    /tmp/runner-disk/runner
done
echo '#### OS COMP TEST GROUP END ltp-{libc} ####'
""")
    subprocess.run(["mcopy", "-i", f"{disk}@@1048576", *files, "::/"], check=True)
    os.environ.update(EXTRA_DISK=str(disk), TEST_OUTER_TIMEOUT="y")


def record_launch(out, args, error):
    from run_evidence import check_source, first_line, runner_sha256, sha256, write_manifest

    manifest = json.loads((out / "manifest.json").read_text())
    check_source(manifest, Path.cwd(), out, "after_build")
    manifest.update(qemu_command=args, launch_check=error or "passed")
    if not error:
        elf = args[args.index("-kernel") + 1]
        disks = [arg[5:].split(",", 1)[0] for arg in args if arg.startswith("file=")]
        extra = [disk for disk in disks if disk != manifest["image"]]
        if configured := os.getenv("EXTRA_DISK"):
            extra = [disk for disk in extra if disk == configured]
        disk = extra[0] if len(extra) == 1 else None
        manifest.update(elf=elf, elf_sha256=sha256(elf), extra_disk=disk,
                        extra_disk_sha256=sha256(disk) if disk else None,
                        runner_sha256=runner_sha256(disk) if disk else None,
                        runner_source_sha256=sha256(ROOT / "runner" / "src" / "main.rs"),
                        qemu_version=first_line(args[0], "--version"))
        manifest["build_environment"] = {k: os.getenv(k) for k in (
            "RUN_MODE", "TEST_ONLY", "MEM", "SMP", "MODE", "FEATURES", "APP_FEATURES",
            "MEMTRACK", "DWARF", "LOG", "LTP_PROFILE", "QEMU_ARGS", "RUSTUP_TOOLCHAIN",
        )}
    write_manifest(out, manifest)


def finish_manifest(out):
    from run_evidence import check_source, sha256, write_manifest

    manifest = json.loads((out / "manifest.json").read_text())
    check_source(manifest, Path.cwd(), out, "end")
    conflicts = []
    for key in ("image", "extra_disk", "elf"):
        if manifest.get(key + "_sha256") and sha256(manifest[key]) != manifest[key + "_sha256"]:
            conflicts.append(key)
    manifest["artifact_conflicts"] = conflicts
    write_manifest(out, manifest)
    return manifest


def contest_profile():
    return os.environ.get("LTP_PROFILE") == "contest"


def contest_manifest_path():
    return ROOT / "runner" / "contest.txt"


def load_contest_cases():
    path = contest_manifest_path()
    data = path.read_bytes()
    if not data or not data.endswith(b"\n") or b"\r" in data:
        raise ValueError(f"{path}: expected non-empty LF-terminated lines")
    names = []
    previous = None
    for number, raw in enumerate(data[:-1].split(b"\n"), 1):
        if not raw:
            raise ValueError(f"{path}:{number}: empty case name")
        if previous is not None:
            if raw == previous:
                raise ValueError(f"{path}:{number}: duplicate case name")
            if raw < previous:
                raise ValueError(f"{path}:{number}: not strictly sorted")
        try:
            name = raw.decode("utf-8")
        except UnicodeDecodeError as exc:
            raise ValueError(f"{path}:{number}: invalid UTF-8 case name") from exc
        names.append(name)
        previous = raw
    return names


def contest_manifest_sha256():
    return hashlib.sha256(contest_manifest_path().read_bytes()).hexdigest()


def discover_cases(arch):
    if contest_profile():
        names = load_contest_cases()
        return {libc: list(names) for libc in LIBCS}
    try:
        from run_evidence import image_files
    except ImportError:
        from scripts.run_evidence import image_files
    image = ROOT / "testdata" / f"sdcard-{arch}.img"
    return {libc: image_files(image, f"/{libc}{LTP_DIR}") for libc in LIBCS}


def run_cli(argv):
    if len(argv) == 3 and argv[1] == "--plan":
        arch = argv[2]
        if arch not in ARCHES:
            return 2
        print(json.dumps(discover_cases(arch)), flush=True)
        return 0
    if len(argv) == 5 and argv[1] == "--run":
        _, _, arch, revision, container = argv
        if arch not in ARCHES:
            return 2
        if not os.environ.get("HOSTFWD_PORT"):
            try:
                from run_evidence import find_hostfwd_port
            except ImportError:
                from scripts.run_evidence import find_hostfwd_port
            os.environ["HOSTFWD_PORT"] = (
                str(find_hostfwd_port(set())) if arch == "la" else "5555"
            )
        cases = discover_cases(arch)
        image = Path("testdata") / f"sdcard-{arch}.img"
        return run_full(arch, revision, container, image, cases)
    return 2


def run_full(arch, revision, container, image, cases, out=Path("/test-results")):
    from run_evidence import check_source, write_manifest

    out = Path(out)
    if (out / "manifest.json").exists():
        raise ValueError("evidence directory already launched")
    timeout = int(os.environ["FULL_TIMEOUT"])
    if timeout <= 0:
        raise ValueError("FULL_TIMEOUT must be positive")
    profile = "contest" if contest_profile() else "full"
    command = ["timeout", "-k", "20s", f"{timeout}s"]
    if (ltp_profile := os.environ.get("LTP_PROFILE")) is not None:
        command.extend(["env", f"LTP_PROFILE={ltp_profile}"])
    command.extend(["sh", "scripts/test.sh", arch])
    inputs = json.loads((out / "inputs.json").read_text())
    replay = inputs.get("replay")
    if replay:
        libc, names = replay["libc"], replay["cases"]
        missing = set(names) - set(cases[libc])
        cases = {libc: names} if names else {}
        command.append(f"replay:{libc}")
    if "planned_expected" in inputs and inputs["planned_expected"] != cases:
        raise ValueError("execution plan does not match discovered cases")
    manifest = {
        "run_id": None, "source_tree": None, "image_sha256": None, "container_id": None,
        **inputs,
        "revision": revision, "patch": "combined.patch", "container": container,
        "arch": arch, "image": str(image), "command": command,
        "mode": "full" if not replay else ("runner" if cases else "guest"),
        "libcs": [libc] if replay else list(cases),
        "expected": cases if all(cases.values()) else None,
        "profile": profile,
        "contest_manifest_sha256": (
            contest_manifest_sha256() if profile == "contest" else None
        ),
        "timing_exclusive": bool(inputs.get("timing_exclusive", False)),
        "timeout_seconds": timeout, "elf_sha256": None, "runner_sha256": None,
        "runner_source_sha256": None, "extra_disk_sha256": None, "qemu_version": None,
        "launch_check": None,
        "qemu_command": None, "build_environment": None,
        "environment": {k: os.environ.get(k) for k in (
            "MEM", "SMP", "SNAPSHOT", "HOSTFWD_PORT", "RUSTUP_TOOLCHAIN", "LTP_PROFILE"
        )},
    }
    check_source(manifest, Path.cwd(), out, "before_build")
    write_manifest(out, manifest)
    log = out / f"{arch}.log"
    stalls = []
    try:
        if replay:
            if missing:
                raise ValueError(f"Unknown LTP cases: {sorted(missing)}")
            prepare_replay(out, arch, replay)
            check_source(manifest, Path.cwd(), out, "after_runner_build")
            write_manifest(out, manifest)
        benchmarks = {} if replay else {libc: benchmark_names(image, libc) for libc in cases}
        if not all(cases.values()) or not all(benchmarks.values()):
            raise ValueError("missing LTP or UnixBench reference data")
        with log.open("xb") as raw, (out / f"{arch}-timeline.log").open("x") as timeline:
            env = dict(os.environ, FULL_RUN_EVIDENCE=str(out))
            if (ltp_profile := os.environ.get("LTP_PROFILE")) is not None:
                env["LTP_PROFILE"] = ltp_profile
            status, launches = capture(command, raw, timeline, stalls, env)
    finally:
        manifest = finish_manifest(out)
    with log.open(errors="replace") as stream:
        summary = coverage(stream, cases, benchmarks)
    if replay:
        with log.open(errors="replace") as stream:
            statuses = [int(m[1]) for line in stream if
                        (m := re.fullmatch(r"REPLAY_STATUS=(\d+)", ANSI.sub("", line).strip()))]
        summary["guest_status"] = statuses
        if statuses != [0]:
            summary["errors"].append(f"unexpected guest status: {statuses}")
    summary["host_exit"] = status
    summary["stalls"] = stalls
    summary["mode"] = manifest["mode"]
    if manifest.get("source_conflict"):
        summary["errors"].append("source conflict")
    if manifest["artifact_conflicts"]:
        summary["errors"].append(f"artifact conflict: {manifest['artifact_conflicts']}")
    if status == 124:
        summary["errors"].append("host timeout")
    if len(launches) != 1:
        summary["errors"].append(f"expected one QEMU launch, found {len(launches)}")
    else:
        try:
            args = shlex.split(launches[0])[1:]
            error = check_launch(args, arch, image)
            if not error and args != manifest["qemu_command"]:
                error = "launch differs from preflight"
        except (ValueError, OSError, subprocess.CalledProcessError) as exc:
            error = f"cannot verify kernel: {exc}"
        if error:
            summary["errors"].append(error)
    summary["complete"] = not summary["errors"] and status == 0
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    if summary["first_panic"]:
        print(f"last_case={summary['last_ltp_case']} first_panic={summary['first_panic']}")
    print(f"complete={summary['complete']} host_exit={status} {summary['errors'][:3]}")
    return 0 if summary["complete"] else 1


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] in ("--plan", "--run"):
        raise SystemExit(run_cli(sys.argv))
    arch, image, snapshot, *args = sys.argv[1:]
    error = check_launch(args, arch, image, snapshot == "y")
    if out := os.getenv("FULL_RUN_EVIDENCE"):
        record_launch(Path(out), args, error)
    sys.exit(error)
