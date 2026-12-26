#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
usage() {
    echo 'Usage: sh scripts/vendor.sh [check | refresh <crate>...]' >&2
    exit 2
}
if [ "$#" -eq 0 ]; then
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT

    # Include the published lockfile for the host tool as well as the kernel lockfile.
    cargo vendor --locked --versioned-dirs "$scratch/kernel"
    # build-std resolves against the pinned toolchain's library/Cargo.lock.
    cargo vendor --locked --versioned-dirs \
        --sync "$scratch/kernel/axconfig-gen-0.2.1/Cargo.toml" \
        --sync runner/Cargo.toml \
        --sync "$(rustc --print sysroot)/lib/rustlib/src/rust/library/Cargo.toml" vendor

    for checksum in vendor/*/.cargo-checksum.json; do
        # Cargo can reuse a previously vendored directory.
        if [ -L "$checksum" ] && [ "$(readlink "$checksum")" = cargo-checksum.json ]; then
            continue
        fi
        mv "$checksum" "${checksum%/*}/cargo-checksum.json"
    done
else
    case "$1" in
        check) [ "$#" -eq 1 ] || usage ;;
        refresh) [ "$#" -gt 1 ] || usage ;;
        *) usage ;;
    esac
fi

# Match the judge's file filtering and exclude packaged Windows binaries.
# Cargo verifies the per-file manifest even for files the compiler never reads.
python3 - "$@" <<'PY'
import hashlib
import json
import subprocess
import sys
from pathlib import Path

filtered_suffixes = {".a", ".lib", ".dll"}

mode = sys.argv[1] if len(sys.argv) > 1 else "sync"
registry_checksums = {}
for checksum in Path("vendor").glob("*/cargo-checksum.json") if mode == "sync" else ():
    manifest = json.loads(checksum.read_text())
    for name in list(manifest["files"]):
        path = Path(name)
        if any(part.startswith(".") for part in path.parts) or path.suffix in filtered_suffixes:
            (checksum.parent / path).unlink(missing_ok=True)
            del manifest["files"][name]
    checksum.write_text(json.dumps(manifest, separators=(",", ":")) + "\n")

# cargo vendor omits path dependencies. Generate per-file manifests for local
# vendor packages so Cargo's vendor checksum covers the patched trees.
if mode == "check":
    packages = {p.parent for p in Path("vendor").glob("*/Cargo.toml")}
    # A linked worktree mounted alone in Docker cannot access its Git directory.
    if subprocess.run(["git", "rev-parse", "--git-dir"], capture_output=True).returncode == 0:
        ignored = subprocess.check_output([
            "git", "ls-files", "--others", "--ignored", "--exclude-standard", "-z", "vendor"
        ]).decode().split("\0")
        unexpected = [p for p in ignored if p and not p.endswith("/.cargo-checksum.json")]
        if unexpected:
            raise SystemExit(f"Ignored vendor files: {unexpected}")
    else:
        print("Git metadata unavailable; check ignored vendor files on host", file=sys.stderr)
else:
    command = ["cargo"]
    if mode == "refresh":
        subprocess.run(["sh", "scripts/prepare-vendor.sh"], check=True)
        command.extend(["--config", "cargo/config.toml"])
    metadata = json.loads(subprocess.check_output(
        command + ["metadata", "--locked", "--offline", "--format-version=1"]
    ))
    local = [
        (p["name"], Path(p["manifest_path"]).parent)
        for p in metadata["packages"] if p["source"] is None
        and Path(p["manifest_path"]).parent.parent == Path("vendor").resolve()
    ]
    names = set(sys.argv[2:])
    # These patched crates still resolve through the registry. Keep the archive
    # checksum from Cargo.lock separate from the hashes of the edited files.
    if mode == "refresh":
        patched = {"axallocator": "0.2.0", "axpoll": "0.1.2", "bitmap-allocator": "0.2.1"}
        for p in metadata["packages"]:
            name = p["name"]
            if name not in names or patched.get(name) != p["version"] or not p["source"]:
                continue
            directory = Path(p["manifest_path"]).parent
            if directory != Path("vendor", f"{name}-{p['version']}").resolve():
                continue
            checksum = json.loads((directory / "cargo-checksum.json").read_text())["package"]
            if not checksum:
                raise SystemExit(f"Missing registry checksum: {directory}")
            registry_checksums[directory] = checksum
            local.append((name, directory))
    missing = names - {name for name, _ in local}
    if missing:
        raise SystemExit(f"Unknown patched crates: {sorted(missing)}")
    packages = {path for name, path in local if not names or name in names}

if not packages:
    raise SystemExit("Missing vendor packages")
failed = False
for package_dir in sorted(packages):
    if not package_dir.is_dir():
        raise SystemExit(f"missing path-patched package: {package_dir}")

    files = {}
    for path in sorted(package_dir.rglob("*")):
        relative = path.relative_to(package_dir)
        if (
            path.name == "cargo-checksum.json"
            or any(part.startswith(".") for part in relative.parts)
            or path.suffix in filtered_suffixes
        ):
            continue
        if path.is_symlink():
            raise SystemExit(f"unexpected symlink in path-patched package: {path}")
        if path.is_file():
            files[relative.as_posix()] = hashlib.sha256(path.read_bytes()).hexdigest()

    checksum = package_dir / "cargo-checksum.json"
    if mode == "check":
        expected = json.loads(checksum.read_text())["files"]
        for name in sorted(files.keys() | expected.keys()):
            if files.get(name) != expected.get(name):
                print(f"Vendor mismatch: {package_dir / name}", file=sys.stderr)
                failed = True
        continue
    temporary = checksum.with_name(checksum.name + ".tmp")
    try:
        temporary.write_text(
            json.dumps({"files": files, "package": registry_checksums.get(package_dir)},
                       separators=(",", ":"), sort_keys=True)
            + "\n"
        )
        temporary.replace(checksum)
    finally:
        temporary.unlink(missing_ok=True)
if failed:
    raise SystemExit(1)
PY
if [ "$#" = 0 ]; then sh scripts/prepare-vendor.sh; fi
