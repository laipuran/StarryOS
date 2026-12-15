#!/bin/sh
set -eu

if [ "$#" -lt 1 ]; then
    echo "Usage: sh scripts/test.sh <rv|la> [filter ...]" >&2
    echo "Examples: sh scripts/test.sh rv; sh scripts/test.sh rv ltp:open10 ltp:openat01" >&2
    exit 2
fi

arch=$1
shift
case "$arch" in rv|la) ;; *) echo 'Expected rv or la' >&2; exit 2 ;; esac
for filter do
    case "$filter" in ''|*[!A-Za-z0-9_.:-]*) echo "Invalid test filter: $filter" >&2; exit 2 ;; esac
done
cd "$(dirname "$0")/.."
run_test() {
    filter=$1
    set -- make "MEM=${MEM:-1G}" "SMP=${SMP:-1}" "QEMU_ARGS=${QEMU_ARGS:-}" \
        RUN_MODE=test "TEST_ONLY=$filter" "SNAPSHOT=${SNAPSHOT:-y}" "test-$arch"
    if [ -n "$filter" ] && [ "${TEST_OUTER_TIMEOUT:-n}" != y ]; then
        timeout --signal=TERM --kill-after=10s "${TEST_TIMEOUT:-1800}s" "$@"
    else
        "$@"
    fi
}
if [ "$#" = 0 ]; then run_test ""; exit; fi
status=0
for filter do
    echo "===== Running $arch test filter: $filter ====="
    if run_test "$filter"; then continue; else result=$?; fi
    if [ "$status" = 0 ]; then status=$result; fi
done
exit "$status"
