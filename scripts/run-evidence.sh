#!/usr/bin/env bash
# Run a verbose command with full output in an evidence log; print only status and path.
set -uo pipefail

if [[ $# -lt 2 ]]; then
    echo "Usage: $0 <log-path> <command> [args...]" >&2
    exit 2
fi

log=$1
shift
mkdir -p "$(dirname -- "$log")"
start=$(date +%s)
"$@" >"$log" 2>&1
rc=$?
end=$(date +%s)
printf 'EVIDENCE_LOG=%s RC=%d SECONDS=%d\n' "$log" "$rc" "$((end - start))"
if [[ $rc -ne 0 ]]; then
    grep -n -m 20 -E 'panicked at|Traceback|Error:|error:|FAIL|ERROR|No such file|not found' "$log" | head -20 || true
    tail -n 20 "$log"
fi
exit "$rc"
