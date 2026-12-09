#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "Usage: bash scripts/test-pipe-atomicity.sh <rv|la>" >&2
    exit 2
fi

arch=$1
case "$arch" in
    rv)
        compiler=riscv64-linux-musl-cc
        make_arch=rv
        ;;
    la)
        compiler=loongarch64-linux-musl-cc
        make_arch=la
        ;;
    *)
        echo "Architecture must be rv or la, got: $arch" >&2
        exit 2
        ;;
esac

repo_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_dir"
source_image="$repo_dir/testdata/sdcard-$arch.img"
selector=musl:pipe_atomicity_testcode.sh
memory=${MEM:-1G}
cpus=${SMP:-2}
snapshot=${SNAPSHOT:-y}

if [[ "$snapshot" != y ]]; then
    echo "Pipe atomicity tests require SNAPSHOT=y" >&2
    exit 2
fi
if [[ ! -f "$source_image" ]]; then
    echo "Test image not found: $source_image" >&2
    exit 1
fi
command -v "$compiler" >/dev/null

mkdir -p "$repo_dir/target/local-tests"
test_dir=$(mktemp -d "$repo_dir/target/local-tests/pipe-atomicity.XXXXXX")
trap 'rm -rf -- "$test_dir"' EXIT
image="$test_dir/sdcard-$arch.img"
probe="$test_dir/pipe_atomicity"
test_script="$test_dir/pipe_atomicity_testcode.sh"
log="$test_dir/qemu.log"

cp --reflink=auto --sparse=auto -- "$source_image" "$image"
"$compiler" -std=gnu11 -O2 -static -pthread \
    "$repo_dir/scripts/pipe-atomicity.c" -o "$probe"
printf '%s\n' \
    '#!/bin/sh' \
    '/musl/pipe_atomicity' \
    'status=$?' \
    'echo "PIPE_ATOMICITY_GUEST_STATUS=$status"' \
    'exit "$status"' > "$test_script"

# Keep host-side paths out of debugfs's own command parser.
(
    cd -- "$test_dir"
    debugfs -w -R 'write pipe_atomicity /musl/pipe_atomicity' "$image" >/dev/null
    debugfs -w -R 'set_inode_field /musl/pipe_atomicity mode 0100755' "$image" >/dev/null
    debugfs -w -R 'write pipe_atomicity_testcode.sh /musl/pipe_atomicity_testcode.sh' "$image" >/dev/null
    debugfs -R 'dump /musl/pipe_atomicity verify-probe' "$image" >/dev/null 2>&1
    debugfs -R 'dump /musl/pipe_atomicity_testcode.sh verify-script' "$image" >/dev/null 2>&1
    cmp -- pipe_atomicity verify-probe
    cmp -- pipe_atomicity_testcode.sh verify-script
)

make "MEM=$memory" "SMP=$cpus" RUN_MODE=test "TEST_ONLY=$selector" "contest-build-$make_arch"
kernel=$(make -s "MEM=$memory" "SMP=$cpus" RUN_MODE=test "TEST_ONLY=$selector" "test-kernel-path-$make_arch")
if [[ "$kernel" != *.elf || ! -f "$kernel" ]]; then
    echo "Expected a built ELF kernel, got: $kernel" >&2
    exit 1
fi
kernel_info=$(file "$kernel")
printf 'QEMU kernel: %s\n' "$kernel_info"
if [[ "$kernel_info" != *ELF* ]]; then
    echo "Kernel image is not ELF: $kernel_info" >&2
    exit 1
fi
raw_bin=$(find "$(dirname -- "$kernel")" -type f -name '*.bin' -print -quit)
if [[ -n "$raw_bin" ]]; then
    echo "Unexpected raw binary in kernel output: $raw_bin" >&2
    exit 1
fi

set +e
timeout "${PIPE_TEST_TIMEOUT:-180}" env -u TEST_SHARD MEM="$memory" SMP="$cpus" \
    QEMU_ARGS="${QEMU_ARGS:-}" TEST_ONLY="$selector" RUN_MODE=test \
    HOSTFWD_PORT="${HOSTFWD_PORT:-15542}" \
    bash "$repo_dir/scripts/run-contest.sh" "$arch" "$kernel" "$image" y 2>&1 | tee "$log"
qemu_status=${PIPESTATUS[0]}
set -e
if [[ "$qemu_status" -ne 0 ]]; then
    echo "QEMU pipe atomicity run failed with status $qemu_status" >&2
    exit "$qemu_status"
fi
if ! grep -Fq 'PIPE_ATOMICITY_GUEST_STATUS=0' "$log"; then
    echo "Guest pipe probe did not report exit status 0" >&2
    exit 1
fi

for case_name in \
    blocking_two_writer_atomicity \
    nonblocking_insufficient_space_eagain_no_partial \
    nonblocking_sufficient_space_full_write \
    resize_wakes_blocked_writer \
    closed_reader_epipe; do
    if ! grep -Fq "PIPE_ATOMICITY_PASS case=$case_name" "$log"; then
        echo "Missing guest assertion result: $case_name" >&2
        exit 1
    fi
done
if ! grep -Fq 'PIPE_ATOMICITY_PASS case=large_nonblocking_short_write' "$log" &&
   ! grep -Fq 'PIPE_ATOMICITY_PASS case=large_nonblocking_eagain_allowed' "$log"; then
    echo "Missing guest assertion result: large write short-write or EAGAIN" >&2
    exit 1
fi

if ! grep -Fq 'PIPE_ATOMICITY_ALL_PASS' "$log"; then
    echo "Guest did not report all pipe atomicity assertions passing" >&2
    exit 1
fi
qemu_kernel_arg=$(printf '%q' "$kernel")
if ! grep -Fq -- "-kernel $qemu_kernel_arg" "$log"; then
    echo "QEMU log does not show the ELF kernel load path" >&2
    exit 1
fi
if ! grep -Fq -- '-snapshot' "$log"; then
    echo "QEMU log does not show snapshot mode" >&2
    exit 1
fi
printf 'Pipe atomicity regression passed on %s (SNAPSHOT=y, SMP=%s).\n' "$arch" "$cpus"
