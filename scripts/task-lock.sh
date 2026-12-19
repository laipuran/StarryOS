#!/bin/sh
# Share one build/test lease for a worktree across shell, Make, container and xtest.
# Sourced callers keep descriptor 9 open; executed callers exec the command with it.
_tl_exec=0
case "${0##*/}" in task-lock.sh) _tl_exec=1 ;; esac
_tl_join() {
    _tl_root=$(CDPATH= cd -- "$_tl_dir/.." && pwd -P) || exit 1
    _tl_token=${XTEST_TASK:-}
    _tl_busy() {
        _tl_detail=$(cat "$_tl_root/target/.xtest-task-info" 2>/dev/null || true)
        [ -n "$_tl_detail" ] || _tl_detail="another build/test task"
        echo "Worktree busy: $_tl_detail holds $_tl_root" >&2
        exit 1
    }
    exec 8<"$_tl_root/scripts"
    if [ -n "$_tl_token" ]; then
        flock -x 8 || exit 1
    else
        flock -n -x 8 || _tl_busy
    fi
    if flock -n -x 7 2>/dev/null; then
        _tl_token=$(tr -d '-\n' < /proc/sys/kernel/random/uuid 2>/dev/null || true)
        if [ -z "$_tl_token" ]; then
            _tl_token=$(od -An -N16 -tx1 /dev/urandom 2>/dev/null | tr -d ' \n' || true)
        fi
        [ -n "$_tl_token" ] || exit 1
        mkdir -p "$_tl_root/target" || exit 1
        printf '%s' "$_tl_token" > "$_tl_root/target/.xtest-task" || exit 1
        _tl_name=$(basename "${1:-$0}" 2>/dev/null || echo task)
        [ -n "$_tl_name" ] || _tl_name=task
        printf '%s pid=%s' "$_tl_name" "$$" > "$_tl_root/target/.xtest-task-info" || exit 1
        XTEST_TASK=$_tl_token
        export XTEST_TASK
    else
        if [ -z "$_tl_token" ]; then _tl_busy; fi
        _tl_owner=$(cat "$_tl_root/target/.xtest-task" 2>/dev/null || true)
        [ "$_tl_owner" = "$_tl_token" ] || _tl_busy
    fi
    # Keep any inherited lease alive until the new descriptor is locked.
    flock -s 7 || exit 1
    exec 9<&7
    exec 8<&-
}
_tl_dir=$(dirname "$0")
[ -f "$_tl_dir/task-lock.sh" ] || _tl_dir=scripts
_tl_join "$@" 7<"$_tl_dir/.." || exit 1
if [ "$_tl_exec" = 1 ] && [ "$#" -gt 0 ]; then
    exec "$@"
fi
