#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "$0")/.." && pwd)
image=${1:?usage: scripts/judge-build.sh <contest-image>}

docker run --rm --pull=never --platform linux/amd64 --network none \
    --mount "type=bind,source=$root,target=/workspace/starryos,readonly" \
    --workdir /workspace/starryos --entrypoint /bin/sh "$image" -c '
        set -eu
        tmp=$(mktemp -d /tmp/starryos-judge.XXXXXX)
        trap '\''rm -rf "$tmp"'\'' EXIT
        source="$tmp/source"
        cargo_home="$tmp/cargo"
        target_dir="$tmp/target"
        mkdir -p "$source" "$cargo_home"
        tar --exclude="./.*" --exclude="*/.*" \
            --exclude="./target" --exclude="./testdata" \
            --exclude="./kernel-rv" --exclude="./kernel-la" \
            --exclude="./*.img" --exclude="./*.elf" --exclude="./*.bin" \
            -cf /tmp/starryos-judge-source.tar .
        tar -xf /tmp/starryos-judge-source.tar -C "$source"
        CARGO_HOME="$cargo_home" RUSTUP_AUTO_INSTALL=0 \
            make -C "$source" all TARGET_DIR="$target_dir"
        readelf -h "$source/kernel-rv" | grep -q "Machine:.*RISC-V"
        readelf -h "$source/kernel-la" | grep -q "Machine:.*LoongArch"
        echo "Offline judge-image build passed; both outputs are the expected ELF architectures."
        qemu-system-riscv64 --version | head -n 1
        qemu-system-loongarch64 --version | head -n 1
    '
