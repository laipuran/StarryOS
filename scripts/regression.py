"""Prepare one host-side evidence directory and run the fixed development image."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def git(*args, cwd=ROOT, **kwargs):
    return subprocess.check_output(["git", *args], cwd=cwd, **kwargs)


def snapshot(root, revision, inputs, out):
    if not inputs:
        return git("diff", "--binary", revision, cwd=root)
    # Use a private index so capturing new build inputs never stages user changes.
    env = dict(os.environ, GIT_INDEX_FILE=str(out / "index"))
    tree = git("write-tree", cwd=root).decode().strip()
    git("read-tree", tree, cwd=root, env=env)
    git("add", "-u", cwd=root, env=env)
    git("--literal-pathspecs", "add", "--", *inputs, cwd=root, env=env)
    return git("diff", "--cached", "--binary", revision, cwd=root, env=env)


def prepare(args, out):
    revision = git("rev-parse", "HEAD").decode().strip()
    untracked = git("ls-files", "--others", "--exclude-standard", "-z").decode().split("\0")
    inputs = {"untracked": list(filter(None, untracked)), "included": args.input, "patches": []}
    base = snapshot(ROOT, revision, args.input, out)
    root = ROOT
    if args.patch:
        # Keep the disposable worktree on the same filesystem as the public disks.
        root = ROOT.parent / f"starryos-{out.name}"
        inputs["worktree"] = str(root)
        print(f"Worktree: {root}", flush=True)
        git("worktree", "add", "--detach", root, revision)
        (out / "base.patch").write_bytes(base)
        if base:
            git("apply", "--index", "-", cwd=root, input=base)
        for i, path in enumerate(args.patch):
            data = path.read_bytes()
            name = f"candidate-{i}.patch"
            (out / name).write_bytes(data)
            inputs["patches"].append({"source": str(path.resolve()), "file": name,
                                      "sha256": hashlib.sha256(data).hexdigest()})
            (out / "inputs.json").write_text(json.dumps(inputs, indent=2))
            git("apply", "--index", "-", cwd=root, input=data)
        base = git("diff", "--binary", revision, cwd=root)
    (out / "combined.patch").write_bytes(base)
    disk = Path("testdata") / f"sdcard-{args.arch}.img"
    if not (root / disk).exists():
        main = Path(git("worktree", "list", "--porcelain", "-z").split(b"\0")[0][9:].decode())
        (root / disk).parent.mkdir(exist_ok=True)
        os.link(main / disk, root / disk)
    if args.runner or args.guest:
        libc, *cases = args.runner or args.guest
        inputs["replay"] = {"libc": libc, "cases": cases if args.runner else []}
        if args.guest:
            shutil.copyfile(cases[0], out / "guest.sh")
    (out / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    return root, revision


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=["rv", "la"])
    parser.add_argument("--patch", action="append", type=Path, default=[])
    parser.add_argument("--input", action="append", default=[])
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--runner", nargs="+", metavar="LIBC_OR_CASE")
    mode.add_argument("--guest", nargs=2, metavar=("LIBC", "SCRIPT"))
    args = parser.parse_args()
    replay = args.runner or args.guest
    if replay and (len(replay) < 2 or replay[0] not in ("musl", "glibc")):
        parser.error("expected musl or glibc followed by cases or a guest script")
    Path("/tmp/opencode").mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix=f"full-{args.arch}-", dir="/tmp/opencode"))
    print(f"Evidence: {out}", flush=True)
    root, revision = prepare(args, out)
    container = ["bash", "scripts/container.sh"]
    image = subprocess.check_output([*container, "--print-image"], cwd=root, text=True).strip()
    toolchain = re.search(r'^channel = "([^"]+)"', (root / "rust-toolchain.toml").read_text(), re.M)[1]
    defaults = {"MEM": "1G", "SMP": "1", "FULL_TIMEOUT": "86400", "HOSTFWD_PORT": ""}
    os.chdir(root)
    os.environ["CONTAINER_TEST_RESULTS_DIR"] = str(out)
    os.execvp("bash", [*container, "env", "RUSTUP_AUTO_INSTALL=0", f"RUSTUP_TOOLCHAIN={toolchain}",
                       "SNAPSHOT=y", *(f"{k}={os.getenv(k, v)}" for k, v in defaults.items()),
                       "python3", "-B", "scripts/test-shards.py", "--full", args.arch, revision, image])


if __name__ == "__main__":
    main()
