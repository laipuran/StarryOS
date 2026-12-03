#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

if [[ "${1:-}" != "--lint-only" ]]; then
    cargo fmt --all -- --check
fi

make prepare-vendor

clippy_cargo_home=$(mktemp -d)
trap 'rm -rf "$clippy_cargo_home"' EXIT
cat >"$clippy_cargo_home/config.toml" <<EOF
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "$root/vendor"
EOF

if rustc --version | grep -q '60dabef95'; then
    # cargo-clippy does not apply the wrapper's crate-specific compatibility flags.
    export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-Zcrate-attr=feature(unsigned_signed_diff) -Zcrate-attr=feature(maybe_uninit_slice)"
fi

check_target() {
    local arch=$1
    local short=$2
    local target=$3
    local config="$root/.axconfig-$short.toml"

    echo "Checking $arch ($target)"
    make "ARCH=$arch" "OUT_CONFIG=$config" defconfig
    CARGO_HOME="$clippy_cargo_home" AX_CONFIG_PATH="$config" cargo --config "$root/cargo/config.toml" \
        clippy --locked --offline -p starryos --bin starryos \
        --target "$target" --features qemu,axfeat/dwarf -- -D warnings
}

check_target riscv64 rv riscv64gc-unknown-none-elf
check_target loongarch64 la loongarch64-unknown-none-softfloat
