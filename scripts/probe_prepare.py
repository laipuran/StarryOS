"""Prepare one probe evidence directory and run the fixed development image."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import uuid

try:
    from run_evidence import check_source, container_id, save_source, sha256, snapshot
except ImportError:
    from scripts.run_evidence import check_source, container_id, save_source, sha256, snapshot


ROOT = Path(__file__).resolve().parents[1]
DEFAULTS = {"MEM": "1G", "SMP": "1", "FULL_TIMEOUT": "86400", "HOSTFWD_PORT": ""}


def git(*args, cwd=ROOT, **kwargs):
    return subprocess.check_output(["git", *args], cwd=cwd, **kwargs)


def prepare(args, out):
    repo = ROOT
    revision = git("rev-parse", "HEAD", cwd=repo).decode().strip()
    untracked = git("ls-files", "--others", "--exclude-standard", "-z", cwd=repo).decode().split("\0")
    inputs = {"untracked": list(filter(None, untracked)), "included": args.input, "patches": []}
    tree, base = snapshot(repo, revision, args.input, out)
    root = repo
    if args.patch:
        # Keep the disposable worktree on the same filesystem as the public disks.
        root = repo.parent / f"starryos-{out.name}"
        inputs["worktree"] = str(root)
        print(f"Worktree: {root}", flush=True)
        git("worktree", "add", "--detach", str(root), revision, cwd=repo)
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
        tree, base = snapshot(root, revision, [], out)
    inputs.update(save_source(root, out, tree, base))
    inputs.update(run_id=uuid.uuid4().hex, parent_run_id=os.getenv("XTEST_PARENT_RUN_ID"),
                  resume_from=None, attempt=1, revision=revision)
    check_source(inputs, root, out, "prepared")
    disk = Path("testdata") / f"sdcard-{args.arch}.img"
    if not (root / disk).exists():
        main = Path(git("worktree", "list", "--porcelain", "-z", cwd=repo).split(b"\0")[0][9:].decode())
        (root / disk).parent.mkdir(exist_ok=True)
        os.link(main / disk, root / disk)
    inputs["replay"] = {"libc": args.libc, "cases": []}
    if args.guest:
        shutil.copyfile(args.source, out / "guest.sh")
        inputs["guest_sha256"] = sha256(out / "guest.sh")
    else:
        try:
            from guest_probe import archive
        except ImportError:
            from scripts.guest_probe import archive
        cflags = getattr(args, "cflag", None)
        inputs["replay"]["probe"] = archive(
            Path(args.source), out, cflags if cflags else None
        )
    inputs["image_sha256"] = sha256(root / disk)
    (out / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    return root, revision


def container_image(root):
    return subprocess.check_output(
        ["bash", "scripts/container.sh", "--print-image"], cwd=root, text=True
    ).strip()


def make_out(arch):
    Path("/tmp/opencode").mkdir(exist_ok=True)
    return Path(tempfile.mkdtemp(prefix=f"full-{arch}-", dir="/tmp/opencode"))


def run(args):
    out = make_out(args.arch)
    root, revision = prepare(args, out)
    inputs = json.loads((out / "inputs.json").read_text())
    image = container_image(root)
    inputs["container_id"] = container_id(image)
    toolchain = re.search(r'^channel = "([^"]+)"', (root / "rust-toolchain.toml").read_text(), re.M)[1]
    resources = {k: os.getenv(k, v) for k, v in DEFAULTS.items()}
    os.chdir(root)
    os.environ["CONTAINER_TEST_RESULTS_DIR"] = str(out)
    (out / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    print(f"Evidence: {out}", flush=True)
    os.execvp("bash", ["bash", "scripts/container.sh",
                       "env", "RUSTUP_AUTO_INSTALL=0", f"RUSTUP_TOOLCHAIN={toolchain}",
                       "SNAPSHOT=y", *(f"{k}={v}" for k, v in resources.items()),
                       "python3", "-B", "scripts/full_run.py", "--run", args.arch, revision, image])


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=["rv", "la"])
    parser.add_argument("--libc", choices=["musl", "glibc"], required=True)
    parser.add_argument("--guest", action="store_true")
    parser.add_argument("--input", action="append", default=[])
    parser.add_argument("--patch", action="append", type=Path, default=[])
    parser.add_argument("--cflag", action="append", default=[])
    parser.add_argument("source", type=Path)
    args = parser.parse_args(argv)
    if not args.source.is_file():
        parser.error("probe source must be a regular file")
    run(args)


if __name__ == "__main__":
    from task_lock import lock_task
    lock_task()
    main()
