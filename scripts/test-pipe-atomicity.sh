#!/usr/bin/env bash
set -euo pipefail
. "$(dirname "$0")/task-lock.sh"
cd "$(dirname "$0")/.."
root=$PWD

inputs=()
while [[ ${1:-} == --input ]]; do
    inputs+=("${2:?expected a repository-relative input}")
    shift 2
done
if [[ $# -ne 1 ]]; then
    echo "Usage: bash scripts/test-pipe-atomicity.sh [--input <path>]... <rv|la>" >&2
    exit 2
fi
arch=$1
case "$arch" in
    rv|la) ;;
    *)
        echo "Architecture must be rv or la, got: $arch" >&2
        exit 2
        ;;
esac
if [[ "${SNAPSHOT:-y}" != y ]]; then
    echo "Pipe atomicity tests require SNAPSHOT=y" >&2
    exit 2
fi

export MEM="${MEM:-1G}"
export SMP="${SMP:-2}"
export HOSTFWD_PORT="${HOSTFWD_PORT:-15542}"
xtest_bin="$root/tools/xtest/target/debug/xtest"
if [[ ! -x $xtest_bin ]] || [[ -n "$(find "$root/tools/xtest" \
        -path "$root/tools/xtest/target" -prune -o -type f \
        -newer "$xtest_bin" -print -quit)" ]]; then
    cargo +stable build --manifest-path tools/xtest/Cargo.toml --locked --offline >&2
fi

capture=$(mktemp "${TMPDIR:-/tmp}/pipe-atomicity-probe.XXXXXX")
trap 'rm -f -- "$capture"' EXIT
args=(
    probe "$arch" tests/probes/pipe-atomicity.c --libc musl
    --cflag=-std=gnu11 --cflag=-O2 --cflag=-static --cflag=-pthread
)
for input in "${inputs[@]}"; do
    args+=(--input "$input")
done
set +e
timeout "${PIPE_TEST_TIMEOUT:-180}s" "$xtest_bin" "${args[@]}" 2>&1 | tee "$capture"
status=${PIPESTATUS[0]}
set -e
if [[ "$status" -ne 0 ]]; then
    exit "$status"
fi

evidences=()
while IFS= read -r line; do
    evidences+=("$line")
done < <(sed -n 's/^Evidence: //p' "$capture")
if [[ ${#evidences[@]} -ne 1 ]]; then
    echo "Pipe atomicity probe did not produce one evidence directory" >&2
    exit 1
fi
if ! python3 -B "$root/scripts/probe_checks.py" pipe "$arch" "${evidences[0]}"; then
    echo "Pipe atomicity regression failed on $arch" >&2
    exit 1
fi
printf 'Pipe atomicity regression passed on %s (SNAPSHOT=y, SMP=%s).\n' "$arch" "$SMP"
