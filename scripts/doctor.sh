#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RUSTUP_AUTO_INSTALL=0
toolchain=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
make --version
rustup run "$toolchain" rustc --version
rustup run "$toolchain" cargo --version
rustup target list --installed --toolchain "$toolchain" | grep -Fx riscv64gc-unknown-none-elf
rustup target list --installed --toolchain "$toolchain" | grep -Fx loongarch64-unknown-none-softfloat
rustup run "$toolchain" cargo fmt --version
rustup run "$toolchain" cargo clippy --version
command -v riscv64-linux-musl-cc
command -v loongarch64-linux-musl-cc
qemu-system-riscv64 --version
qemu-system-loongarch64 --version
command -v mkimage
command -v sudo
rust-objcopy --version
gdb-multiarch --version
