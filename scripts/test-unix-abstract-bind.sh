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
    echo "Usage: bash scripts/test-unix-abstract-bind.sh [--input <path>]... <rv|la>" >&2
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
if [[ "${CI_TEST:-n}" = y ]]; then
    echo "unix_abstract_bind cannot capture guest status with CI_TEST=y" >&2
    exit 2
fi
if [[ "${SNAPSHOT:-y}" != y ]]; then
    echo "unix_abstract_bind requires SNAPSHOT=y to protect the root disk" >&2
    exit 2
fi
if [[ -n "${EXTRA_DISK:-}" ]]; then
    echo "unix_abstract_bind uses its own private replay disk; unset EXTRA_DISK" >&2
    exit 2
fi

export MEM="${MEM:-1G}"
export SMP="${SMP:-1}"
export HOSTFWD_PORT="${HOSTFWD_PORT:-5555}"
xtest_bin="$root/tools/xtest/target/debug/xtest"
if [[ ! -x $xtest_bin ]] || [[ -n "$(find "$root/tools/xtest" \
        -path "$root/tools/xtest/target" -prune -o -type f \
        -newer "$xtest_bin" -print -quit)" ]]; then
    cargo +stable build --manifest-path tools/xtest/Cargo.toml --locked --offline >&2
fi

capture=$(mktemp "${TMPDIR:-/tmp}/unix-abstract-probe.XXXXXX")
trap 'rm -f -- "$capture"' EXIT
args=(
    probe "$arch" tests/probes/unix_abstract_bind_regression.c --libc all
    --cflag=-std=c11 --cflag=-static --cflag=-O2 --cflag=-Wall
    --cflag=-Wextra --cflag=-Werror --cflag=-pthread
)
for input in "${inputs[@]}"; do
    args+=(--input "$input")
done
set +e
timeout "${UNIX_ABSTRACT_BIND_TIMEOUT:-180}s" "$xtest_bin" "${args[@]}" 2>&1 | tee "$capture"
status=${PIPESTATUS[0]}
set -e
if [[ "$status" -ne 0 ]]; then
    exit "$status"
fi

evidences=()
while IFS= read -r line; do
    evidences+=("$line")
done < <(sed -n 's/^Evidence: //p' "$capture")
if [[ ${#evidences[@]} -ne 2 ]]; then
    echo "Expected musl and glibc probe evidence directories, got ${#evidences[@]}" >&2
    exit 1
fi
if ! python3 -B "$root/scripts/probe_checks.py" unix "$arch" "${evidences[@]}"; then
    echo "Unix abstract bind regression failed on $arch" >&2
    exit 1
fi
if [[ "${UNIX_ABSTRACT_BIND_TEST_FORCE_FAILURE:-0}" = 1 ]]; then
    echo "INTENTIONAL guest regression failure requested" >&2
    exit 1
fi
printf 'Unix abstract bind regression passed on %s (SNAPSHOT=y, SMP=%s).\n' "$arch" "$SMP"
