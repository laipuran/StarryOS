#!/bin/sh
set -eu
. "$(dirname "$0")/task-lock.sh"

case "$1" in
    rv) target=riscv64gc-unknown-linux-musl; cc=riscv64-linux-musl-cc ;;
    la) target=loongarch64-unknown-linux-musl; cc=loongarch64-linux-musl-cc ;;
    *) exit 2 ;;
esac
out="target/runner/$1"
mkdir -p "$out"
# The musl targets request libunwind; the contest GCC toolchains provide
# the static unwinder as libgcc_eh instead.
printf 'INPUT(-lgcc_eh)\n' > "$out/libunwind.a"
# LLVM lowers byte equality to bcmp, which these musl builds omit. memcmp
# provides the same zero/nonzero contract.
export RUSTFLAGS="-Clink-self-contained=no -Clinker=$cc -Ctarget-feature=+crt-static -Clink-arg=-static -Lnative=$PWD/$out -Clink-arg=-Wl,-u,memcmp,--defsym=bcmp=memcmp"
cargo --config cargo/config.toml build --offline --locked --release \
    --manifest-path runner/Cargo.toml --target "$target" --target-dir "$out" \
    -Zbuild-std=std,panic_abort -Zbuild-std-features=panic_immediate_abort

if [ "$2" = --build-only ]; then exit 0; fi

image=$(mktemp "$out/disk.XXXXXX")
trap 'rm -f "$image"' EXIT
# Keep the runner at 1 MiB. Basic mounts the second partition read-write.
truncate -s 33M "$image"
sfdisk --quiet "$image" <<'EOF'
label: dos
start=2048,size=32768,type=06
start=34816,size=32768,type=06
EOF
mkfs.vfat -F 16 --offset=2048 -n STARRY "$image" 16384
mkfs.vfat -F 16 -a -R 1 --offset=34816 -n DATA "$image" 16384
mcopy -i "$image@@1048576" "$out/$target/release/ltp-runner" ::/runner
mv "$image" "$2"
