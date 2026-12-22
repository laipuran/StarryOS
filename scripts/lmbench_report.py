"""Summarize lmbench measurements from captured contest logs."""

from __future__ import annotations

import argparse
import json
import re
import statistics
import sys
from pathlib import Path

SCHEMA_VERSION = 1
NUMBER = r"([0-9]+(?:\.[0-9]+)?)"

START = re.compile(r"#### OS COMP TEST GROUP START (lmbench-\w+) ####")
END = re.compile(r"#### OS COMP TEST GROUP END (lmbench-\w+) ####")
CTX_HEADER = re.compile(r'"size=\S+\s+ovr=' + NUMBER)
CTX_LINE = re.compile(r"^\s*(2|4|8|16|24|32|64|96)\s+" + NUMBER + r"\s*$")

METRIC_PATTERNS = (
    ("simple_syscall_us", re.compile(r"Simple syscall:\s*" + NUMBER + r"\s+microseconds")),
    ("simple_read_us", re.compile(r"Simple read:\s*" + NUMBER + r"\s+microseconds")),
    ("simple_write_us", re.compile(r"Simple write:\s*" + NUMBER + r"\s+microseconds")),
    ("simple_stat_us", re.compile(r"Simple stat:\s*" + NUMBER + r"\s+microseconds")),
    ("simple_fstat_us", re.compile(r"Simple fstat:\s*" + NUMBER + r"\s+microseconds")),
    ("simple_open_close_us", re.compile(r"Simple open/close:\s*" + NUMBER + r"\s+microseconds")),
    ("select_100_us", re.compile(r"Select on 100 fd's:\s*" + NUMBER + r"\s+microseconds")),
    ("signal_install_us", re.compile(r"Signal handler installation:\s*" + NUMBER + r"\s+microseconds")),
    ("signal_catch_us", re.compile(r"Signal handler overhead:\s*" + NUMBER + r"\s+microseconds")),
    ("protection_fault_us", re.compile(r"Protection fault:\s*" + NUMBER + r"\s+microseconds")),
    ("pipe_latency_us", re.compile(r"Pipe latency:\s*" + NUMBER + r"\s+microseconds")),
    ("fork_exit_us", re.compile(r"Process fork\+exit:\s*" + NUMBER + r"\s+microseconds")),
    ("fork_execve_us", re.compile(r"Process fork\+execve:\s*" + NUMBER + r"\s+microseconds")),
    ("fork_shell_us", re.compile(r"Process fork\+/bin/sh -c:\s*" + NUMBER + r"\s+microseconds")),
    ("file_write_kb_s", re.compile(r"File .+ write bandwidth:\s*" + NUMBER + r"\s*KB/sec")),
    ("pagefault_us", re.compile(r"Pagefaults on .+:\s*" + NUMBER + r"\s+microseconds")),
    ("pipe_bandwidth_mb_s", re.compile(r"Pipe bandwidth:\s*" + NUMBER + r"\s*MB/sec")),
)


def infer_arch(path: Path, text: str) -> str:
    """Infer rv/la from a file name or parent directory, then boot text."""
    for part in [path.name, *reversed(path.parts[:-1])]:
        match = re.search(r"(?:^|[-_.])(la|rv)(?:[-_.]|$)", part.lower())
        if match:
            return match.group(1)
    sample = text[:4000].lower()
    if "loongarch" in sample:
        return "la"
    if "riscv" in sample:
        return "rv"
    return "unknown"


def parse_text(text: str, path: Path) -> tuple[list[dict], list[str]]:
    records: list[dict] = []
    errors: list[str] = []
    current = None
    in_ctx = False
    arch = infer_arch(path, text)

    for lineno, raw in enumerate(text.splitlines(), 1):
        line = raw.rstrip("\r")
        started = START.search(line)
        if started:
            if current is not None:
                errors.append(
                    f"{path}:{lineno}: new group before END for {current['group']} "
                    f"(started line {current['line']})"
                )
                records.append(current)
            group = started.group(1)
            current = {
                "path": str(path),
                "line": lineno,
                "group": group,
                "libc": group.split("-", 1)[1],
                "arch": arch,
                "metrics": {},
                "complete": False,
            }
            in_ctx = False
            continue

        ended = END.search(line)
        if ended:
            if current is None:
                errors.append(f"{path}:{lineno}: END without START for {ended.group(1)}")
            elif current["group"] != ended.group(1):
                errors.append(
                    f"{path}:{lineno}: END {ended.group(1)} does not match "
                    f"START {current['group']} (line {current['line']})"
                )
            else:
                current["complete"] = True
                records.append(current)
                current = None
                in_ctx = False
            continue

        if current is None:
            continue

        context = CTX_HEADER.search(line)
        if context:
            in_ctx = True
            current["metrics"]["ctx_ovr_us"] = float(context.group(1))
            continue

        if in_ctx:
            context_line = CTX_LINE.match(line)
            if context_line:
                current["metrics"][f"ctx_{context_line.group(1)}_us"] = float(context_line.group(2))
                continue
            if line.strip():
                in_ctx = False
            else:
                continue

        for key, pattern in METRIC_PATTERNS:
            match = pattern.search(line)
            if match:
                current["metrics"][key] = float(match.group(1))
                break

    if current is not None:
        errors.append(
            f"{path}:{current['line']}: missing END for {current['group']}"
        )
        records.append(current)
    if "panicked at" in text:
        errors.append(f"{path}: panic in log")
    return records, errors


def collect_files(paths: list[Path]) -> list[Path]:
    files: list[Path] = []
    seen: set[Path] = set()
    for raw in paths:
        path = raw.expanduser()
        if not path.exists():
            raise FileNotFoundError(str(path))
        if path.is_dir():
            candidates = sorted(p for p in path.rglob("*.log") if p.is_file())
        else:
            candidates = [path]
        for candidate in candidates:
            resolved = candidate.resolve()
            if resolved not in seen:
                seen.add(resolved)
                files.append(candidate)
    return files


def parse_paths(paths: list[Path]) -> tuple[list[dict], list[str], list[str]]:
    groups: list[dict] = []
    errors: list[str] = []
    files = collect_files(paths)
    for path in files:
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
        except OSError as exc:
            errors.append(f"{path}: {exc}")
            continue
        records, file_errors = parse_text(text, path)
        groups.extend(records)
        errors.extend(file_errors)
    return groups, errors, [str(path) for path in files]


def aggregate(groups: list[dict]) -> dict[tuple[str, str], dict[str, dict]]:
    values: dict[tuple[str, str], dict[str, list[float]]] = {}
    for group in groups:
        if not group["complete"]:
            continue
        key = (group["arch"], group["libc"])
        bucket = values.setdefault(key, {})
        for metric, value in group["metrics"].items():
            bucket.setdefault(metric, []).append(value)
    summary: dict[tuple[str, str], dict[str, dict]] = {}
    for key, metrics in values.items():
        summary[key] = {}
        for metric, samples in metrics.items():
            summary[key][metric] = {
                "n": len(samples),
                "median": statistics.median(samples),
                "min": min(samples),
                "max": max(samples),
            }
    return summary


def compare(base_groups: list[dict], target_groups: list[dict]) -> list[dict]:
    base = aggregate(base_groups)
    target = aggregate(target_groups)
    rows: list[dict] = []
    for key in sorted(base.keys() & target.keys()):
        arch, libc = key
        for metric in sorted(base[key].keys() & target[key].keys()):
            before = base[key][metric]
            after = target[key][metric]
            delta = after["median"] - before["median"]
            percent = (delta / before["median"] * 100.0) if before["median"] else None
            rows.append(
                {
                    "arch": arch,
                    "libc": libc,
                    "metric": metric,
                    "base": before,
                    "target": after,
                    "delta_median": delta,
                    "delta_percent": percent,
                }
            )
    return rows


def format_number(value: float) -> str:
    return f"{value:.6g}"


def print_groups(groups: list[dict]) -> None:
    for group in groups:
        state = "ok" if group["complete"] else "incomplete"
        metrics = " ".join(
            f"{key}={format_number(value)}" for key, value in sorted(group["metrics"].items())
        )
        print(
            f"{group['path']}:{group['line']} {group['arch']}/{group['libc']} "
            f"{group['group']} {state} {metrics}".rstrip()
        )


def print_comparison(rows: list[dict]) -> None:
    print("arch/libc\tmetric\tbase_median\ttarget_median\tdelta\tpercent\tbase_n\ttarget_n")
    for row in rows:
        before = row["base"]
        after = row["target"]
        percent = "n/a" if row["delta_percent"] is None else f"{row['delta_percent']:+.2f}%"
        print(
            f"{row['arch']}/{row['libc']}\t{row['metric']}\t"
            f"{format_number(before['median'])}\t{format_number(after['median'])}\t"
            f"{row['delta_median']:+.6g}\t{percent}\t{before['n']}\t{after['n']}"
        )


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="*", type=Path, help="log file(s) or directories to scan for *.log")
    parser.add_argument("--base", type=Path, help="baseline log file or directory")
    parser.add_argument("--target", type=Path, help="candidate log file or directory")
    parser.add_argument("--json", action="store_true", help="emit machine-readable JSON")
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if (args.base is None) != (args.target is None):
        parser.error("--base and --target must be supplied together")
    if args.base is not None and args.paths:
        parser.error("use either positional paths or --base/--target")
    if args.base is None and not args.paths:
        parser.error("provide log paths or --base/--target")

    if args.base is not None:
        try:
            base_groups, base_errors, base_files = parse_paths([args.base])
            target_groups, target_errors, target_files = parse_paths([args.target])
        except FileNotFoundError as exc:
            print(f"lmbench_report: missing path: {exc}", file=sys.stderr)
            return 1
        errors = base_errors + target_errors
        if not any(group["complete"] for group in base_groups):
            errors.append(f"no complete lmbench groups in base: {args.base}")
        if not any(group["complete"] for group in target_groups):
            errors.append(f"no complete lmbench groups in target: {args.target}")
        rows = compare(base_groups, target_groups)
        if not rows:
            errors.append("no comparable lmbench metrics found")
        payload = {
            "schema_version": SCHEMA_VERSION,
            "base_files": base_files,
            "target_files": target_files,
            "comparison": rows,
            "errors": errors,
        }
        if args.json:
            print(json.dumps(payload, ensure_ascii=False, indent=2))
        else:
            print_comparison(rows)
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        return 1 if errors else 0

    try:
        groups, errors, files = parse_paths(args.paths)
    except FileNotFoundError as exc:
        print(f"lmbench_report: missing path: {exc}", file=sys.stderr)
        return 1
    if not groups:
        errors.append("no lmbench groups found")
    payload = {
        "schema_version": SCHEMA_VERSION,
        "files": files,
        "groups": groups,
        "errors": errors,
    }
    if args.json:
        print(json.dumps(payload, ensure_ascii=False, indent=2))
    else:
        print_groups(groups)
    for error in errors:
        print(f"ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
