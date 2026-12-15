#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=${TEST_RESULTS_DIR:-/tmp/opencode/starryos-shards}
mkdir -p "$out"
out=$(realpath "$out")
if [[ -n ${TEST_RESUME_FROM:-} ]]; then
    resume=$(realpath "$TEST_RESUME_FROM")
    if [[ ! -f $resume || $resume != "$out/"* ]]; then
        echo "Expected an existing results file under $out" >&2
        exit 2
    fi
    set -- "$@" --resume-from "/test-results/${resume#"$out/"}"
fi
export CONTAINER_TEST_RESULTS_DIR="$out"
exec bash scripts/container.sh env "MEM=${MEM:-1G}" "SMP=${SMP:-1}" \
    "SNAPSHOT=${SNAPSHOT:-y}" "TEST_TIMEOUT=${TEST_TIMEOUT:-1800}" \
    "TEST_MIN_MEM_GIB=${TEST_MIN_MEM_GIB:-2}" "TEST_LTP_TIMEOUT=${TEST_LTP_TIMEOUT:-300}" \
    "TEST_BATCH_SIZE=${TEST_BATCH_SIZE:-32}" "TEST_CPU_AFFINITY=${TEST_CPU_AFFINITY:-}" \
    TEST_RESULTS_DIR=/test-results python3 -B scripts/test-shards.py "$@"
