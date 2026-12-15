#!/usr/bin/env python3
"""Run test-image scripts and LTP files as isolated, reusable-kernel shards."""

from __future__ import annotations

import csv
import hashlib
import os
import re
import signal
import socket
import subprocess
import sys
import time
from collections import deque
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import TextIO


ROOT = Path(__file__).resolve().parent.parent
ARCHES = ("rv", "la")
LIBCS = ("musl", "glibc")
LTP_DIR = "/ltp/testcases/bin"
SELECTOR_RE = re.compile(r"^[A-Za-z0-9_.:+-]+$")
MULTI_SELECTOR_RE = re.compile(r"^[A-Za-z0-9_.,:+-]+$")
LTP_RUN_RE = re.compile(r"RUN LTP CASE ([^\s]+)")
LTP_END_RE = re.compile(r"(?:END|FAIL) LTP CASE ([^\s]+)\s*:\s*(-?\d+)")
MEMORY_SIZE_RE = re.compile(
    r"^([0-9]+(?:\.[0-9]+)?)([KMGTPE]?)(?:i?B)?$", re.IGNORECASE
)
POLL_INTERVAL_SECONDS = 0.5
RESOURCE_INTERVAL_SECONDS = 1.0


@dataclass
class Task:
    arch: str
    selector: str
    label: str
    log_path: Path


@dataclass
class RunningTask:
    task: Task
    process: subprocess.Popen[bytes]
    log: TextIO
    started: float
    deadline: float
    hostfwd_port: int | None


def memory_size_bytes(memory: str) -> int:
    match = MEMORY_SIZE_RE.fullmatch(memory.strip())
    if match is None:
        raise ValueError(f"Unsupported QEMU memory size: {memory}")
    amount = float(match.group(1))
    unit = match.group(2).upper()
    result = int(amount * 1024 ** ("KMGTPE".index(unit) + 1 if unit else 0))
    if result <= 0:
        raise ValueError(f"QEMU memory size must be positive: {memory}")
    return result


def memory_admission_limit(
    mem_available_bytes: int,
    min_mem_bytes: int,
    vm_memory_reserve_bytes: int,
    max_jobs: int,
) -> int:
    if vm_memory_reserve_bytes <= 0 or max_jobs < 0:
        raise ValueError("VM memory reserve must be positive and max_jobs nonnegative")
    headroom = max(0, mem_available_bytes - min_mem_bytes)
    return min(max_jobs, headroom // vm_memory_reserve_bytes)


def image_files(image: Path, directory: str) -> list[str]:
    result = subprocess.run(
        ["debugfs", "-R", f"ls -p {directory}", str(image)],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"debugfs failed for {image}:{directory}: "
            f"{result.stderr.strip() or result.stdout.strip()}"
        )

    names: list[str] = []
    for line in result.stdout.splitlines():
        fields = line.strip("/").split("/")
        if len(fields) < 6:
            continue
        mode, name = fields[1], fields[4]
        if mode.startswith("100") and name not in (".", ".."):
            names.append(name)
    return sorted(set(names))


def discover_tasks(arch: str, log_root: Path, batch_size: int) -> list[Task]:
    image = ROOT / "testdata" / f"sdcard-{arch}.img"
    if not image.is_file():
        raise RuntimeError(
            f"Missing test image: {image}. Prepare it with: sh scripts/fetch-test-images.sh {arch}"
        )

    tasks: list[Task] = []
    for libc in LIBCS:
        scripts = [
            name
            for name in image_files(image, f"/{libc}")
            if name.endswith("_testcode.sh") and name != "ltp_testcode.sh"
        ]
        if not scripts:
            raise RuntimeError(f"No *_testcode.sh scripts found in /{libc} on {image}")
        for script in scripts:
            label = f"{arch}-{libc}-{script}"
            tasks.append(
                Task(
                    arch,
                    f"{libc}:{script}",
                    label,
                    log_root / f"{label}.log",
                )
            )

        cases = image_files(image, f"/{libc}{LTP_DIR}")
        if not cases:
            raise RuntimeError(f"No LTP files found in /{libc}{LTP_DIR} on {image}")
        invalid_cases = [case for case in cases if not SELECTOR_RE.fullmatch(case)]
        if invalid_cases:
            raise RuntimeError(
                f"Unsupported LTP filename(s) in /{libc}{LTP_DIR}: "
                + ", ".join(invalid_cases[:5])
            )
        for start in range(0, len(cases), batch_size):
            batch = cases[start : start + batch_size]
            label = f"{arch}-ltp-{libc}-batch-{start // batch_size + 1:04d}"
            tasks.append(
                Task(
                    arch,
                    f"ltp-batch:{libc}:{','.join(batch)}",
                    label,
                    log_root / f"{label}.log",
                )
            )

    return tasks


def interleave_tasks(tasks_by_arch: dict[str, list[Task]]) -> deque[Task]:
    tasks = deque()
    max_tasks = max((len(tasks) for tasks in tasks_by_arch.values()), default=0)
    for index in range(max_tasks):
        for arch in ARCHES:
            if index < len(tasks_by_arch.get(arch, [])):
                tasks.append(tasks_by_arch[arch][index])
    return tasks


def select_tasks(
    tasks_by_arch: dict[str, list[Task]],
    arches: list[str],
    selectors: list[str],
    log_root: Path,
) -> deque[Task]:
    selected: list[Task] = []
    unknown: list[str] = []
    for selector in selectors:
        matches: list[Task] = []
        if selector.startswith("ltp:"):
            parts = selector.removeprefix("ltp:").split(":", 1)
            if len(parts) == 1:
                libcs, case = LIBCS, parts[0]
            elif parts[0] in LIBCS:
                libcs, case = (parts[0],), parts[1]
            else:
                libcs, case = (), ""
            if case and SELECTOR_RE.fullmatch(case):
                for arch in arches:
                    for libc in libcs:
                        for batch_task in tasks_by_arch.get(arch, []):
                            prefix = f"ltp-batch:{libc}:"
                            if not batch_task.selector.startswith(prefix):
                                continue
                            if case not in batch_task.selector[len(prefix) :].split(
                                ","
                            ):
                                continue
                            label = f"{arch}-ltp-{libc}-{case}"
                            matches.append(
                                Task(
                                    arch,
                                    f"ltp-batch:{libc}:{case}",
                                    label,
                                    log_root / f"{label}.log",
                                )
                            )
        elif selector.startswith("ltp-batch:"):
            parts = selector.removeprefix("ltp-batch:").split(":", 1)
            if len(parts) == 2 and parts[0] in LIBCS:
                libc, cases = parts[0], parts[1].split(",")
                if cases and all(SELECTOR_RE.fullmatch(case) for case in cases):
                    for arch in arches:
                        available_cases = {
                            case
                            for batch_task in tasks_by_arch.get(arch, [])
                            if batch_task.selector.startswith(f"ltp-batch:{libc}:")
                            for case in batch_task.selector.split(":", 2)[2].split(",")
                        }
                        if set(cases).issubset(available_cases):
                            label_hash = hashlib.sha256(selector.encode()).hexdigest()[
                                :12
                            ]
                            label = f"{arch}-ltp-{libc}-batch-{label_hash}"
                            matches.append(
                                Task(
                                    arch,
                                    selector,
                                    label,
                                    log_root / f"{label}.log",
                                )
                            )
        elif selector.startswith(("musl:", "glibc:")):
            matches = [
                task
                for arch in arches
                for task in tasks_by_arch.get(arch, [])
                if task.selector == selector
            ]
        else:
            matches = [
                task
                for arch in arches
                for libc in LIBCS
                for task in tasks_by_arch.get(arch, [])
                if task.selector == f"{libc}:{selector}"
            ]
        if matches:
            selected.extend(matches)
        else:
            unknown.append(selector)

    if unknown:
        raise RuntimeError(
            f"Unknown selector(s) for {', '.join(arches)}: "
            + ", ".join(unknown)
        )
    deduplicated = {
        (task.arch, task.selector): task for task in selected
    }
    return interleave_tasks(
        {
            arch: [
                task
                for task in deduplicated.values()
                if task.arch == arch
            ]
            for arch in arches
        }
    )


def ltp_selector_parts(selector: str) -> tuple[str, list[str]] | None:
    parts = selector.split(":", 2)
    if len(parts) != 3 or parts[0] != "ltp-batch" or parts[1] not in LIBCS:
        return None
    cases = parts[2].split(",")
    if not cases or any(not SELECTOR_RE.fullmatch(case) for case in cases):
        return None
    return parts[1], cases


def ltp_case_markers(log_path: Path | None) -> tuple[set[str], set[str]]:
    started: set[str] = set()
    ended: set[str] = set()
    if log_path is None or not log_path.is_file():
        return started, ended

    with log_path.open(encoding="utf-8", errors="replace") as log:
        for line in log:
            run_match = LTP_RUN_RE.search(line)
            if run_match:
                started.add(run_match.group(1))
            end_match = LTP_END_RE.search(line)
            if end_match:
                ended.add(end_match.group(1))
    return started, ended


def recovered_ltp_task(
    source: Task, libc: str, case: str, log_root: Path
) -> Task:
    selector = f"ltp-batch:{libc}:{case}"
    label_hash = hashlib.sha256(
        f"{source.selector}\0{case}".encode()
    ).hexdigest()[:12]
    label = f"{source.arch}-ltp-{libc}-resume-{label_hash}-{case}"
    return Task(source.arch, selector, label, log_root / f"{label}.log")


def unstarted_ltp_tasks(task: Task, log_root: Path) -> list[Task]:
    parts = ltp_selector_parts(task.selector)
    if parts is None:
        return []
    libc, cases = parts
    started, _ = ltp_case_markers(task.log_path)
    if not started:
        # Keep a pre-test boot failure for explicit resume rather than
        # requeuing the same case indefinitely and truncating its log.
        return []
    return [
        recovered_ltp_task(task, libc, case, log_root)
        for case in cases
        if case not in started
    ]


def task_for_resume(
    arch: str,
    selector: str,
    tasks_by_arch: dict[str, list[Task]],
    log_root: Path,
) -> Task:
    for task in tasks_by_arch.get(arch, []):
        if task.selector == selector:
            return Task(
                task.arch,
                task.selector,
                task.label,
                log_root / f"{task.label}.log",
            )

    parts = ltp_selector_parts(selector)
    if parts is None:
        raise RuntimeError(f"Cannot resume unknown shard: {arch} {selector}")
    libc, cases = parts
    available_cases = {
        case
        for task in tasks_by_arch.get(arch, [])
        if (batch := ltp_selector_parts(task.selector)) is not None
        and batch[0] == libc
        for case in batch[1]
    }
    unknown_cases = [case for case in cases if case not in available_cases]
    if unknown_cases:
        raise RuntimeError(
            f"Cannot resume LTP case(s) missing from {arch}/{libc} image: "
            + ", ".join(unknown_cases[:5])
        )
    label_hash = hashlib.sha256(selector.encode()).hexdigest()[:12]
    label = f"{arch}-ltp-{libc}-resume-{label_hash}"
    return Task(arch, selector, label, log_root / f"{label}.log")


def select_resume_tasks(
    tasks_by_arch: dict[str, list[Task]],
    arches: list[str],
    results_csv: Path,
    log_root: Path,
) -> deque[Task]:
    with results_csv.open(newline="", encoding="utf-8") as results_file:
        reader = csv.DictReader(results_file)
        required_columns = {"arch", "selector", "status", "log"}
        if not required_columns.issubset(reader.fieldnames or set()):
            raise RuntimeError(f"Invalid resume results CSV: {results_csv}")
        rows = list(reader)

    selected_arches = set(arches)
    previous_cases: dict[tuple[str, str], tuple[set[str], set[str]]] = {}
    for row in rows:
        arch = row["arch"]
        parts = ltp_selector_parts(row["selector"])
        if arch not in selected_arches or parts is None:
            continue
        status = row["status"]
        if status.startswith("not_run") or status == "launch_error":
            continue
        previous_cases[(arch, row["selector"])] = ltp_case_markers(
            Path(row["log"]) if row.get("log") else None
        )

    queued: dict[tuple[str, str], Task] = {}
    for row in rows:
        arch = row["arch"]
        if arch not in selected_arches:
            continue
        selector = row["selector"]
        status = row["status"]
        task = task_for_resume(arch, selector, tasks_by_arch, log_root)
        parts = ltp_selector_parts(selector)
        if parts is None:
            if status not in {"finished", "timeout"}:
                queued[(arch, selector)] = task
            continue

        libc, cases = parts
        if status.startswith("not_run") or status == "launch_error":
            started: set[str] = set()
        else:
            started, _ = previous_cases.get(
                (arch, selector),
                ltp_case_markers(Path(row["log"]) if row.get("log") else None),
            )

        completed_elsewhere = {
            case
            for previous_selector, (other_started, _) in previous_cases.items()
            if previous_selector[0] == arch
            and (other_parts := ltp_selector_parts(previous_selector[1])) is not None
            and other_parts[0] == libc
            and previous_selector[1] != selector
            for case in other_parts[1]
            if case in other_started
        }
        unstarted = [
            case
            for case in cases
            if case not in started and case not in completed_elsewhere
        ]
        if not unstarted:
            continue
        if len(unstarted) == len(cases):
            queued[(arch, selector)] = task
        else:
            for case in unstarted:
                recovered = recovered_ltp_task(task, libc, case, log_root)
                queued[(arch, recovered.selector)] = recovered

    return interleave_tasks(
        {
            arch: [
                task
                for (task_arch, _), task in queued.items()
                if task_arch == arch
            ]
            for arch in arches
        }
    )


def make_args(memory: str, cpus: str, target: str) -> list[str]:
    return [
        "make",
        "--no-print-directory",
        f"MEM={memory}",
        f"SMP={cpus}",
        "TEST_ONLY=",
        target,
    ]


def build_kernel(arch: str, memory: str, cpus: str, log_root: Path) -> Path:
    build_log = log_root / f"build-{arch}.log"
    with build_log.open("w", encoding="utf-8") as log:
        result = subprocess.run(
            make_args(memory, cpus, f"test-kernel-{arch}"),
            cwd=ROOT,
            stdout=log,
            stderr=subprocess.STDOUT,
            check=False,
        )
    if result.returncode != 0:
        raise RuntimeError(
            f"Kernel build failed for {arch} (exit {result.returncode}); "
            f"see {build_log}"
        )

    path_result = subprocess.run(
        make_args(memory, cpus, f"test-kernel-path-{arch}"),
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    kernel = Path(path_result.stdout.strip())
    if not kernel.is_file():
        raise RuntimeError(f"Built kernel not found: {kernel}")
    return kernel


def mem_available_bytes() -> int:
    for line in Path("/proc/meminfo").read_text(encoding="ascii").splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) * 1024
    raise RuntimeError("MemAvailable is absent from /proc/meminfo")


def cpu_totals() -> tuple[int, int]:
    values = [
        int(value)
        for value in Path("/proc/stat").read_text().splitlines()[0].split()[1:]
    ]
    total = sum(values)
    idle = values[3] + (values[4] if len(values) > 4 else 0)
    return total, idle


def find_hostfwd_port(active_ports: set[int]) -> int:
    candidates = [5555, *range(20_000, 65_536)]
    for port in candidates:
        if port in active_ports:
            continue
        sockets: list[socket.socket] = []
        try:
            for sock_type in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
                sock = socket.socket(socket.AF_INET, sock_type)
                sockets.append(sock)
                sock.bind(("0.0.0.0", port))
            return port
        except OSError:
            pass
        finally:
            for sock in sockets:
                sock.close()
    raise RuntimeError("No available host-forward port for a LoongArch VM")


def finish(
    running: RunningTask,
    status: str,
    results: csv.writer,
    completed: int,
    total: int,
    active_count: int,
) -> int:
    return_code = running.process.returncode
    duration = time.monotonic() - running.started
    running.log.close()
    results.writerow(
        [
            running.task.arch,
            running.task.selector,
            status,
            "" if return_code is None else return_code,
            f"{duration:.1f}",
            str(running.task.log_path),
        ]
    )
    print(
        f"[{completed}/{total}] {running.task.arch} {running.task.label}: "
        f"{status} rc={return_code} ({duration:.1f}s), active={active_count}",
        flush=True,
    )
    return completed + 1


def stop_running(
    active: list[RunningTask],
    status: str,
    results: csv.writer,
    completed: int,
    total: int,
) -> int:
    for running in active:
        if running.process.poll() is None:
            try:
                os.killpg(running.process.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
    grace_deadline = time.monotonic() + 10
    while time.monotonic() < grace_deadline and any(
        running.process.poll() is None for running in active
    ):
        time.sleep(0.1)

    for running in active:
        if running.process.poll() is None:
            try:
                os.killpg(running.process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        running.process.wait()
        completed = finish(
            running, status, results, completed, total, active_count=0
        )
    active.clear()
    return completed


def write_not_run(
    pending: deque[Task], status: str, results: csv.writer
) -> None:
    while pending:
        task = pending.popleft()
        results.writerow([task.arch, task.selector, status, "", "0", ""])


def run_tasks(
    tasks: deque[Task],
    kernels: dict[str, Path],
    jobs: int,
    script_timeout_seconds: float,
    ltp_timeout_seconds: float,
    min_mem_bytes: int,
    vm_memory_reserve_bytes: int,
    memory: str,
    cpus: str,
    snapshot: str,
    results_file: TextIO,
    resource_file: TextIO,
) -> tuple[int, int, int, str | None]:
    result_writer = csv.writer(results_file)
    resource_writer = csv.writer(resource_file)
    result_writer.writerow(
        ["arch", "selector", "status", "return_code", "duration_s", "log"]
    )
    resource_writer.writerow(
        ["elapsed_s", "mem_available_gib", "cpu_busy_pct", "load1", "active"]
    )

    total = len(tasks)
    completed = 0
    active: list[RunningTask] = []
    active_ports: set[int] = set()
    min_mem = mem_available_bytes()
    peak_cpu = 0.0
    start = time.monotonic()
    last_resource_sample = start
    previous_total, previous_idle = cpu_totals()
    abort_reason: str | None = None

    try:
        while tasks or active:
            now = time.monotonic()
            for running in list(active):
                return_code = running.process.poll()
                if return_code is not None:
                    status = "finished"
                    active.remove(running)
                    if running.hostfwd_port is not None:
                        active_ports.discard(running.hostfwd_port)
                    running.log.close()
                    duration = now - running.started
                    result_writer.writerow(
                        [
                            running.task.arch,
                            running.task.selector,
                            status,
                            return_code,
                            f"{duration:.1f}",
                            str(running.task.log_path),
                        ]
                    )
                    completed += 1
                    recovered = unstarted_ltp_tasks(
                        running.task, running.task.log_path.parent
                    )
                    if recovered:
                        for task in reversed(recovered):
                            tasks.appendleft(task)
                        total += len(recovered)
                        print(
                            f"{running.task.arch} {running.task.label}: "
                            f"queued {len(recovered)} unstarted LTP case(s) "
                            "individually",
                            flush=True,
                        )
                    if completed % 20 == 0 or completed == total:
                        print(
                            f"[{completed}/{total}] completed; "
                            f"active={len(active)}, pending={len(tasks)}",
                            flush=True,
                        )
                elif now >= running.deadline:
                    try:
                        os.killpg(running.process.pid, signal.SIGTERM)
                    except ProcessLookupError:
                        pass
                    try:
                        running.process.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        try:
                            os.killpg(running.process.pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                        running.process.wait()
                    active.remove(running)
                    if running.hostfwd_port is not None:
                        active_ports.discard(running.hostfwd_port)
                    running.log.close()
                    duration = now - running.started
                    result_writer.writerow(
                        [
                            running.task.arch,
                            running.task.selector,
                            "timeout",
                            running.process.returncode,
                            f"{duration:.1f}",
                            str(running.task.log_path),
                        ]
                    )
                    completed += 1
                    print(
                        f"[{completed}/{total}] {running.task.arch} "
                        f"{running.task.label}: timeout",
                        flush=True,
                    )
                    recovered = unstarted_ltp_tasks(
                        running.task, running.task.log_path.parent
                    )
                    if recovered:
                        for task in reversed(recovered):
                            tasks.appendleft(task)
                        total += len(recovered)
                        print(
                            f"queued {len(recovered)} unstarted LTP case(s) "
                            "individually",
                            flush=True,
                        )
                results_file.flush()

            available = mem_available_bytes()
            min_mem = min(min_mem, available)
            if available < min_mem_bytes:
                abort_reason = (
                    f"MemAvailable below {min_mem_bytes / 1024**3:.2f} GiB "
                    f"({available / 1024**3:.2f} GiB)"
                )
                completed = stop_running(
                    active, "resource_guard", result_writer, completed, total
                )
                write_not_run(tasks, "not_run_resource_guard", result_writer)
                results_file.flush()
                break

            while tasks:
                available = mem_available_bytes()
                min_mem = min(min_mem, available)
                if available < min_mem_bytes:
                    break
                active_limit = memory_admission_limit(
                    available,
                    min_mem_bytes,
                    vm_memory_reserve_bytes,
                    jobs,
                )
                if len(active) >= active_limit:
                    break
                task = tasks.popleft()
                hostfwd_port = (
                    find_hostfwd_port(active_ports) if task.arch == "la" else None
                )
                if hostfwd_port is not None:
                    active_ports.add(hostfwd_port)
                task.log_path.parent.mkdir(parents=True, exist_ok=True)
                log = task.log_path.open("w", encoding="utf-8", errors="replace")
                env = os.environ.copy()
                env.update(
                    {
                        "MEM": memory,
                        "SMP": cpus,
                        "SNAPSHOT": snapshot,
                        "TEST_SHARD": task.selector,
                    }
                )
                if hostfwd_port is not None:
                    env["HOSTFWD_PORT"] = str(hostfwd_port)
                command = [
                    "bash",
                    "scripts/run-contest.sh",
                    task.arch,
                    str(kernels[task.arch]),
                    str(ROOT / "testdata" / f"sdcard-{task.arch}.img"),
                    snapshot,
                ]
                started = time.monotonic()
                timeout_seconds = (
                    ltp_timeout_seconds
                    if task.selector.startswith("ltp-batch:")
                    else script_timeout_seconds
                )
                try:
                    process = subprocess.Popen(
                        command,
                        cwd=ROOT,
                        env=env,
                        stdout=log,
                        stderr=subprocess.STDOUT,
                        start_new_session=True,
                    )
                except OSError as error:
                    log.write(f"Failed to start QEMU runner: {error}\n")
                    log.close()
                    if hostfwd_port is not None:
                        active_ports.discard(hostfwd_port)
                    result_writer.writerow(
                        [
                            task.arch,
                            task.selector,
                            "launch_error",
                            "",
                            "0",
                            str(task.log_path),
                        ]
                    )
                    completed += 1
                    results_file.flush()
                    continue
                active.append(
                    RunningTask(
                        task,
                        process,
                        log,
                        started,
                        started + timeout_seconds,
                        hostfwd_port,
                    )
                )

            if tasks and not active:
                available = mem_available_bytes()
                min_mem = min(min_mem, available)
                if available >= min_mem_bytes and memory_admission_limit(
                    available,
                    min_mem_bytes,
                    vm_memory_reserve_bytes,
                    jobs,
                ) == 0:
                    abort_reason = (
                        f"Insufficient memory headroom for one {memory} test VM "
                        f"above the {min_mem_bytes / 1024**3:.2f} GiB reserve"
                    )
                    write_not_run(tasks, "not_run_resource_admission", result_writer)
                    results_file.flush()
                    break

            if not active and not tasks:
                break

            now = time.monotonic()
            if now - last_resource_sample >= RESOURCE_INTERVAL_SECONDS:
                total_cpu, idle_cpu = cpu_totals()
                delta_total = max(1, total_cpu - previous_total)
                busy = 100.0 * (
                    1.0 - (idle_cpu - previous_idle) / delta_total
                )
                previous_total, previous_idle = total_cpu, idle_cpu
                peak_cpu = max(peak_cpu, busy)
                resource_writer.writerow(
                    [
                        f"{now - start:.1f}",
                        f"{available / 1024**3:.3f}",
                        f"{busy:.1f}",
                        f"{os.getloadavg()[0]:.2f}",
                        len(active),
                    ]
                )
                resource_file.flush()
                last_resource_sample = now
            time.sleep(POLL_INTERVAL_SECONDS)
    except KeyboardInterrupt:
        abort_reason = "interrupted"
        completed = stop_running(
            active, "interrupted", result_writer, completed, total
        )
        write_not_run(tasks, "not_run_interrupted", result_writer)
        results_file.flush()

    return completed, total, min_mem, abort_reason


def main() -> int:
    if len(sys.argv) == 5 and sys.argv[1] == "--full":
        from full_run import run_full

        arch, revision, container = sys.argv[2:]
        if arch not in ARCHES:
            return 2
        if not os.environ.get("HOSTFWD_PORT"):
            os.environ["HOSTFWD_PORT"] = str(find_hostfwd_port(set())) if arch == "la" else "5555"
        image = Path("testdata") / f"sdcard-{arch}.img"
        cases = {libc: image_files(image, f"/{libc}{LTP_DIR}") for libc in LIBCS}
        return run_full(arch, revision, container, image, cases)

    if len(sys.argv) < 3:
        print(
            "Usage: test-shards.py <rv|la|all> <jobs> "
            "[--resume-from <results.csv> | selector ...]",
            file=sys.stderr,
        )
        return 2

    arch_arg, jobs_arg, *arguments = sys.argv[1:]
    resume_from: Path | None = None
    if "--resume-from" in arguments:
        option_index = arguments.index("--resume-from")
        if option_index + 1 >= len(arguments):
            print("--resume-from requires a results.csv path", file=sys.stderr)
            return 2
        if len(arguments) != option_index + 2:
            print("--resume-from cannot be combined with selectors", file=sys.stderr)
            return 2
        resume_from = Path(arguments[option_index + 1])
        selectors: list[str] = []
    else:
        selectors = arguments

    if arch_arg not in (*ARCHES, "all"):
        print("Architecture must be rv, la, or all", file=sys.stderr)
        return 2
    try:
        jobs = int(jobs_arg)
    except ValueError:
        print("Concurrency must be an integer from 1 to 64", file=sys.stderr)
        return 2
    if not 1 <= jobs <= 64:
        print("Concurrency must be an integer from 1 to 64", file=sys.stderr)
        return 2
    for selector in selectors:
        if not MULTI_SELECTOR_RE.fullmatch(selector):
            print(f"Invalid shard selector: {selector}", file=sys.stderr)
            return 2

    cpu_affinity = os.getenv("TEST_CPU_AFFINITY")
    if cpu_affinity:
        if jobs != 1:
            print("TEST_CPU_AFFINITY requires concurrency 1", file=sys.stderr)
            return 2
        try:
            cpu = int(cpu_affinity)
            if cpu not in os.sched_getaffinity(0):
                raise ValueError("CPU is outside the container's allowed affinity")
            os.sched_setaffinity(0, {cpu})
        except (AttributeError, OSError, ValueError) as error:
            print(f"Invalid TEST_CPU_AFFINITY={cpu_affinity!r}: {error}", file=sys.stderr)
            return 2
        print(f"Shard runner and QEMU pinned to container CPU {cpu}", flush=True)

    try:
        script_timeout_seconds = float(os.getenv("TEST_TIMEOUT", "1800"))
        ltp_timeout_seconds = float(os.getenv("TEST_LTP_TIMEOUT", "300"))
        min_mem_gib = float(os.getenv("TEST_MIN_MEM_GIB", "2"))
        batch_size = int(os.getenv("TEST_BATCH_SIZE", "32"))
        memory = os.getenv("MEM", "1G")
        vm_memory_reserve_bytes = memory_size_bytes(memory)
        if (
            script_timeout_seconds <= 0
            or ltp_timeout_seconds <= 0
            or min_mem_gib <= 0
            or not 1 <= batch_size <= 256
        ):
            raise ValueError
    except ValueError:
        print(
            "TEST_TIMEOUT, TEST_LTP_TIMEOUT, and TEST_MIN_MEM_GIB must be positive "
            "numbers; MEM must be a positive QEMU memory size",
            file=sys.stderr,
        )
        return 2

    arches = list(ARCHES if arch_arg == "all" else (arch_arg,))
    if resume_from is not None and not resume_from.is_file():
        print(f"Resume results file does not exist: {resume_from}", file=sys.stderr)
        return 2
    results_base = Path(os.getenv("TEST_RESULTS_DIR", "/tmp/opencode/starryos-shards"))
    results_base.mkdir(parents=True, exist_ok=True)
    run_stamp = datetime.now().strftime("%Y%m%d-%H%M%S-%f")
    log_root = results_base / run_stamp
    log_root.mkdir()

    try:
        tasks_by_arch = {
            arch: discover_tasks(arch, log_root, batch_size) for arch in arches
        }
        tasks = (
            select_resume_tasks(tasks_by_arch, arches, resume_from, log_root)
            if resume_from is not None
            else (
                select_tasks(tasks_by_arch, arches, selectors, log_root)
                if selectors
                else interleave_tasks(tasks_by_arch)
            )
        )
        if not tasks:
            if resume_from is not None:
                print(f"No unfinished shards found in {resume_from}", flush=True)
                return 0
            raise RuntimeError("No test shards selected")

        print(
            f"{'Resuming' if resume_from is not None else 'Discovered'} "
            f"{len(tasks)} shard(s) across {', '.join(arches)}; "
            f"concurrency cap={jobs}, VM memory reserve="
            f"{vm_memory_reserve_bytes / 1024**3:.3f} GiB, "
            f"LTP batch={batch_size}, "
            f"timeouts=script:{script_timeout_seconds:g}s/"
            f"LTP-batch:{ltp_timeout_seconds:g}s",
            flush=True,
        )
        cpus = os.getenv("SMP", "1")
        snapshot = os.getenv("SNAPSHOT", "y")
        if snapshot not in ("y", "n"):
            raise RuntimeError(f"SNAPSHOT must be y or n, got: {snapshot}")

        kernels: dict[str, Path] = {}
        for arch in arches:
            print(f"Building reusable {arch} test kernel once...", flush=True)
            kernels[arch] = build_kernel(arch, memory, cpus, log_root)
            print(f"{arch} kernel: {kernels[arch]}", flush=True)

        with (
            (log_root / "results.csv").open(
                "w", newline="", encoding="utf-8"
            ) as results_file,
            (log_root / "resources.csv").open(
                "w", newline="", encoding="utf-8"
            ) as resource_file,
        ):
            completed, total, min_mem, abort_reason = run_tasks(
                tasks,
                kernels,
                jobs,
                script_timeout_seconds,
                ltp_timeout_seconds,
                int(min_mem_gib * 1024**3),
                vm_memory_reserve_bytes,
                memory,
                cpus,
                snapshot,
                results_file,
                resource_file,
            )

        summary = log_root / "summary.txt"
        with summary.open("w", encoding="utf-8") as output:
            output.write(f"architectures={','.join(arches)}\n")
            output.write(f"concurrency={jobs}\n")
            output.write("memory_admission=adaptive\n")
            output.write(
                f"vm_memory_reserve_gib={vm_memory_reserve_bytes / 1024**3:.3f}\n"
            )
            output.write(f"ltp_batch_size={batch_size}\n")
            output.write(f"script_timeout_seconds={script_timeout_seconds:g}\n")
            output.write(f"ltp_timeout_seconds={ltp_timeout_seconds:g}\n")
            output.write(f"resumed_from={resume_from or 'none'}\n")
            output.write(f"selected_shards={total}\n")
            output.write(f"finished_or_stopped={completed}\n")
            output.write(f"min_mem_available_gib={min_mem / 1024**3:.3f}\n")
            output.write(f"abort_reason={abort_reason or 'none'}\n")
            output.write(f"results_csv={log_root / 'results.csv'}\n")
            output.write(f"resources_csv={log_root / 'resources.csv'}\n")
        print(f"Summary: {summary}", flush=True)
        print(summary.read_text(encoding="utf-8"), end="", flush=True)

        if abort_reason:
            return 2
        with (log_root / "results.csv").open(
            newline="", encoding="utf-8"
        ) as results_file:
            rows = list(csv.DictReader(results_file))
        return 1 if any(
            row["status"] != "finished" or row["return_code"] != "0"
            for row in rows
        ) else 0
    except (OSError, RuntimeError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        print(f"Partial output directory: {log_root}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
