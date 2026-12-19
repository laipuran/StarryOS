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
if [[ $# -lt 2 ]]; then
    echo "Usage: test-shards.sh [--input <path>]... <rv|la|all> <jobs> [selector ...]" >&2
    exit 2
fi
arch=$1
jobs=$2
shift 2
out=${TEST_RESULTS_DIR:-/tmp/opencode/starryos-shards}
mkdir -p "$out"
out=$(realpath "$out")
if [[ -n ${TEST_RESUME_FROM:-} ]]; then
    if [[ $# -ne 0 ]]; then
        echo "--resume-from cannot be combined with selectors" >&2
        exit 2
    fi
    if [[ ! -f $TEST_RESUME_FROM ]]; then
        echo "Expected an existing results file under $out" >&2
        exit 2
    fi
    resume=$(realpath "$TEST_RESUME_FROM")
    if [[ $resume != "$out/"* ]]; then
        echo "Expected an existing results file under $out" >&2
        exit 2
    fi
    action=(resume "$resume" --arch "$arch")
else
    action=(scan "$arch")
fi
xtest_bin="$root/tools/xtest/target/debug/xtest"
if [[ ! -x $xtest_bin ]] || [[ -n "$(find "$root/tools/xtest" \
        -path "$root/tools/xtest/target" -prune -o -type f \
        -newer "$xtest_bin" -print -quit)" ]]; then
    cargo +stable build --manifest-path tools/xtest/Cargo.toml --locked --offline >&2
fi
args=("${action[@]}" -j "$jobs" --results-dir "$out")
for input in "${inputs[@]}"; do
    args+=(--input "$input")
done
if [[ ${action[0]} == resume ]]; then
    exec "$xtest_bin" "${args[@]}"
fi
if [[ $# -gt 0 ]]; then
    exec "$xtest_bin" "${args[@]}" -- "$@"
fi
exec "$xtest_bin" "${args[@]}"
