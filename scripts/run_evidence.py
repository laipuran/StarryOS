"""Source and artifact identities shared by host preparation and VM runs."""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import socket
import stat
import subprocess
import sys
import tempfile


def git(*args, cwd, **kwargs):
    return subprocess.check_output(["git", *args], cwd=cwd, **kwargs)


def git_path(root, name):
    path = Path(os.fsdecode(git("rev-parse", "--git-path", name, cwd=root).rstrip(b"\n")))
    return path if path.is_absolute() else root / path


def snapshot(root, revision, inputs, out):
    # Include staged additions but never refresh or write the user's index.
    index = git_path(root, "index")
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        private = Path(tmp).resolve() / "index"
        shutil.copyfile(index, private)
        env = dict(os.environ, GIT_INDEX_FILE=str(private))
        git("add", "-u", cwd=root, env=env)
        if inputs:
            git("--literal-pathspecs", "add", "--", *inputs, cwd=root, env=env)
        tree = git("write-tree", cwd=root, env=env).decode().strip()
    patch = git("diff", "--binary", "--no-ext-diff", "--no-textconv", revision, tree, cwd=root)
    exclude = git_path(root, "info/exclude")
    contents = exclude.read_bytes() if exclude.is_file() else b""
    (out / "git-exclude").write_bytes(contents)
    return tree, patch


def save_source(root, out, tree, patch):
    (out / "combined.patch").write_bytes(patch)
    (out / "source.ls-tree").write_bytes(git("ls-tree", "-rz", tree, cwd=root))
    return {"source_tree": tree, "source_verified": False, "source_checks": {}, "source_conflict": False,
            "patch": "combined.patch", "patch_sha256": hashlib.sha256(patch).hexdigest()}


def source_status(root, out, tree):
    # A linked worktree's Git directory is outside the container mount. Use
    # the captured tree for tracked paths and Git's ignore rules for additions.
    entries = (out / "source.ls-tree").read_bytes()
    unknown = False
    for entry in entries.split(b"\0"):
        if not entry:
            continue
        info, name = entry.split(b"\t", 1)
        mode, kind, oid = info.split()
        if kind != b"blob":
            unknown = True
            continue
        path = root / os.fsdecode(name)
        try:
            bits = path.lstat().st_mode
            if stat.S_ISLNK(bits):
                actual, data = b"120000", os.fsencode(os.readlink(path))
            elif stat.S_ISREG(bits):
                actual = b"100755" if bits & stat.S_IXUSR else b"100644"
                data = path.read_bytes()
            else:
                return "conflict"
        except (FileNotFoundError, NotADirectoryError):
            return "conflict"
        digest = hashlib.sha1() if len(oid) == 40 else hashlib.sha256()
        digest.update(f"blob {len(data)}\0".encode())
        digest.update(data)
        if mode != actual or oid != digest.hexdigest().encode():
            return "conflict"
    with tempfile.TemporaryDirectory() as tmp:
        env = dict(os.environ, GIT_DIR=tmp, GIT_WORK_TREE=str(root.resolve()),
                   GIT_INDEX_FILE=f"{tmp}/index")
        algorithm = "sha256" if len(tree) == 64 else "sha1"
        git("init", "-q", f"--object-format={algorithm}", cwd=root, env=env)
        exclude = out / "git-exclude"
        if exclude.is_file():
            target = Path(tmp) / "info" / "exclude"
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(exclude.read_bytes())
        git("update-index", "-z", "--index-info", input=entries, cwd=root, env=env)
        actual_tree = git("write-tree", "--missing-ok", cwd=root, env=env).decode().strip()
        if actual_tree != tree:
            return "unknown"
        others = git("ls-files", "--others", "--exclude-standard", "-z", cwd=root, env=env)
    if others:
        return "untracked"
    return "unknown" if unknown else "verified"


def check_source(manifest, root, out, phase):
    try:
        tree = manifest.get("source_tree")
        status = source_status(root, out, tree) if tree else "unknown"
    except (OSError, ValueError, subprocess.CalledProcessError):
        status = "unknown"
    checks = manifest.setdefault("source_checks", {})
    if status == "untracked" and "verified" in checks.values():
        status = "conflict"
    checks[phase] = status
    if status == "conflict":
        manifest["source_conflict"] = True
    manifest["source_verified"] = (phase == "end" and not manifest.get("source_conflict")
                                   and set(checks.values()) == {"verified"})
    return status


def sha256(path):
    digest = hashlib.sha256()
    try:
        with Path(path).open("rb") as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
    except OSError:
        return None
    return digest.hexdigest()


def first_line(*command):
    try:
        result = subprocess.check_output(command, text=True, stderr=subprocess.PIPE)
        return result.splitlines()[0] if result.strip() else None
    except (OSError, ValueError, subprocess.CalledProcessError):
        return None


def container_id(image):
    value = first_line("docker", "image", "inspect", "--format", "{{.Id}}", image)
    return value if value and re.fullmatch("sha256:[0-9a-f]{64}", value) else None


def runner_sha256(disk):
    try:
        runner = subprocess.check_output(["mcopy", "-i", f"{disk}@@1048576", "::/runner", "-"],
                                         stderr=subprocess.PIPE)
    except (OSError, subprocess.CalledProcessError):
        return None
    return hashlib.sha256(runner).hexdigest() if runner else None


def write_manifest(out, manifest):
    tmp = out / "manifest.json.tmp"
    tmp.write_text(json.dumps(manifest, indent=2) + "\n")
    tmp.replace(out / "manifest.json")


def image_files(image: Path, directory: str) -> list[str]:
    result = subprocess.run(
        ["debugfs", "-R", f"ls -p {directory}", str(image)],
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


def prepare_shards(out, image, included):
    root = Path.cwd()
    revision = git("rev-parse", "HEAD", cwd=root).decode().strip()
    tree, patch = snapshot(root, revision, included, out)
    inputs = save_source(root, out, tree, patch)
    inputs.update(revision=revision, included=included, parent_run_id=os.getenv("XTEST_PARENT_RUN_ID"),
                  container=image, container_id=container_id(image))
    check_source(inputs, root, out, "prepared")
    (out / "inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")


if __name__ == "__main__":
    prepare_shards(Path(sys.argv[1]), sys.argv[2], sys.argv[3:])
