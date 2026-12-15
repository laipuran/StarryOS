#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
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

# Match the judge's file filtering and exclude packaged Windows binaries.
# Cargo verifies the per-file manifest even for files the compiler never reads.
python3 - <<'PY'
import hashlib
import json
import subprocess
from pathlib import Path

filtered_suffixes = {".a", ".lib", ".dll"}

for checksum in Path("vendor").glob("*/cargo-checksum.json"):
    manifest = json.loads(checksum.read_text())
    for name in list(manifest["files"]):
        path = Path(name)
        if any(part.startswith(".") for part in path.parts) or path.suffix in filtered_suffixes:
            (checksum.parent / path).unlink(missing_ok=True)
            del manifest["files"][name]
    checksum.write_text(json.dumps(manifest, separators=(",", ":")) + "\n")

# cargo vendor omits path dependencies. Generate per-file manifests for local
# vendor packages so Cargo's vendor checksum covers the patched trees.
metadata = json.loads(
    subprocess.run(
        ["cargo", "metadata", "--locked", "--offline", "--format-version=1"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
)
vendor_dir = Path("vendor").resolve()
path_packages = set()
for package in metadata["packages"]:
    if package.get("source") is not None:
        continue
    package_dir = Path(package["manifest_path"]).resolve().parent
    try:
        package_dir.relative_to(vendor_dir)
    except ValueError:
        continue
    path_packages.add(package_dir)

for package_dir in sorted(path_packages):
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
    temporary = checksum.with_name(checksum.name + ".tmp")
    try:
        temporary.write_text(
            json.dumps({"files": files, "package": None}, separators=(",", ":"), sort_keys=True)
            + "\n"
        )
        temporary.replace(checksum)
    finally:
        temporary.unlink(missing_ok=True)
PY
sh scripts/prepare-vendor.sh
