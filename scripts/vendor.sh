#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT

# Include the published lockfile for the host tool as well as the kernel lockfile.
cargo vendor --locked --versioned-dirs "$scratch/kernel"
cargo vendor --locked --versioned-dirs \
    --sync "$scratch/kernel/axconfig-gen-0.2.1/Cargo.toml" vendor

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
import json
from pathlib import Path

for checksum in Path("vendor").glob("*/cargo-checksum.json"):
    manifest = json.loads(checksum.read_text())
    for name in list(manifest["files"]):
        path = Path(name)
        if any(part.startswith(".") for part in path.parts) or path.suffix in {".a", ".lib", ".dll"}:
            (checksum.parent / path).unlink(missing_ok=True)
            del manifest["files"][name]
    checksum.write_text(json.dumps(manifest, separators=(",", ":")) + "\n")
PY
sh scripts/prepare-vendor.sh
