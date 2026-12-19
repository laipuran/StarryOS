"""Run the legacy host regression command through the Rust xtest lifecycle."""

import argparse
import os
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parents[1]
BINARY = Path("tools/xtest/target/debug/xtest")


def parse(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=["rv", "la"])
    parser.add_argument("--patch", action="append", type=Path, default=[])
    parser.add_argument("--input", action="append", default=[])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--runner", nargs="+", metavar="LIBC_OR_CASE")
    mode.add_argument("--guest", nargs=2, metavar=("LIBC", "SCRIPT"))
    mode.add_argument("--probe", nargs=2, metavar=("LIBC", "SOURCE"))
    args = parser.parse_args(argv)
    replay = args.runner or args.guest or args.probe
    if args.probe and not Path(args.probe[1]).is_file():
        parser.error("probe source must be a regular file")
    if replay and (len(replay) < 2 or replay[0] not in ("musl", "glibc")):
        parser.error("expected musl or glibc followed by cases or a guest script")
    return args


def xtest_binary():
    binary = ROOT / BINARY
    sources = [ROOT / "tools/xtest/Cargo.toml", ROOT / "tools/xtest/Cargo.lock"]
    src = ROOT / "tools/xtest/src"
    if src.is_dir():
        sources.extend(sorted(src.rglob("*.rs")))
    sources = [path for path in sources if path.is_file()]
    if binary.is_file() and all(binary.stat().st_mtime >= path.stat().st_mtime for path in sources):
        return binary
    result = subprocess.run(
        ["cargo", "+stable", "build", "--manifest-path", "tools/xtest/Cargo.toml",
         "--locked", "--offline"],
        cwd=ROOT,
    )
    if result.returncode != 0:
        raise SystemExit(result.returncode)
    if not binary.is_file():
        raise SystemExit(f"missing xtest binary after build: {binary}")
    return binary


def _options(args):
    options = []
    for value in args.input:
        options.extend(["--input", str(value)])
    for value in args.patch:
        options.extend(["--patch", str(value)])
    return options


def command(args, binary):
    cmd = [str(binary)]
    if args.runner is not None:
        libc, *cases = args.runner
        cmd.extend(["run", args.arch, "--libc", libc, *_options(args), *cases])
    elif args.guest is not None:
        libc, script = args.guest
        cmd.extend(["probe", args.arch, "--libc", libc, *_options(args), "--guest", str(script)])
    elif args.probe is not None:
        libc, source = args.probe
        cmd.extend(["probe", args.arch, "--libc", libc, *_options(args), str(source)])
    else:
        cmd.extend(["full", args.arch, *_options(args)])
    return cmd


def resolve_paths(args):
    if args.probe is not None:
        args.probe[1] = str(Path(args.probe[1]).resolve())
    if args.guest is not None:
        args.guest[1] = str(Path(args.guest[1]).resolve())
    args.patch = [path.resolve() for path in args.patch]
    return args


def main(argv=None):
    args = resolve_paths(parse(argv))
    os.chdir(ROOT)
    binary = xtest_binary()
    os.execvp(str(binary), command(args, binary))


if __name__ == "__main__":
    from task_lock import lock_task
    lock_task()
    main()
