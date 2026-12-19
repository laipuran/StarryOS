#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
image=starryos-dev:20260510
if [[ ${1:-} == --print-image ]]; then echo "$image"; exit; fi
if [[ $# == 0 ]]; then set -- bash; fi
# xtest uses the host stable toolchain, which the pinned image does not ship.
if [[ $# == 2 && ( "$1 $2" == "just check" || "$1 $2" == "bash scripts/check.sh" ) ]]; then
    if ! base=$(git merge-base HEAD origin/oskernel-2026) ||
        ! git diff --quiet "$base" -- tools/xtest ||
        ! untracked=$(git ls-files --others --exclude-standard -- tools/xtest) ||
        [[ -n $untracked ]]; then
        just check-xtest
    fi
fi
name="starryos-dev-$$-$RANDOM"
parent_pid=$PPID
if [[ ${XTEST_CONTAINER_PARENT_PID:-} =~ ^[0-9]+$ ]]; then
    parent_pid=$XTEST_CONTAINER_PARENT_PID
fi
docker_pid=
watchdog_pid=
stop_container() {
    docker stop --timeout 5 "$name" >/dev/null 2>&1 \
        || docker rm --force "$name" >/dev/null 2>&1 || true
}
stop_watchdog() {
    if [[ -n $watchdog_pid ]]; then
        kill "$watchdog_pid" 2>/dev/null || true
        wait "$watchdog_pid" 2>/dev/null || true
        watchdog_pid=
    fi
}
close_lease_fds() {
    local fd
    [[ -n ${XTEST_CONTAINER_LEASE_FDS:-} ]] || return 0
    for fd in ${XTEST_CONTAINER_LEASE_FDS//,/ }; do
        if [[ $fd =~ ^[0-9]+$ ]] && (( fd > 2 )); then
            exec {fd}<&-
        fi
    done
}
terminate_container() {
    stop_container
    if [[ -n $docker_pid ]]; then
        kill -TERM "$docker_pid" 2>/dev/null || true
        sleep 1
        kill -KILL "$docker_pid" 2>/dev/null || true
        wait "$docker_pid" 2>/dev/null || true
    fi
    # The client may have created the container during shutdown.
    stop_container
}
watch_parent() {
    close_lease_fds
    local shell_pid=$1 original_parent=$2 stat state current_parent
    while kill -0 "$shell_pid" 2>/dev/null; do
        if [[ -r /proc/$shell_pid/stat ]] && read -r stat < "/proc/$shell_pid/stat"; then
            stat=${stat##*) }
            read -r state current_parent _ <<< "$stat"
            if [[ -n $current_parent && $current_parent != "$original_parent" ]]; then
                if ! kill -TERM "$shell_pid" 2>/dev/null; then
                    terminate_container
                fi
                return
            fi
        fi
        sleep 0.2
    done
    terminate_container
}
interrupt() {
    trap '' INT TERM HUP
    stop_watchdog
    terminate_container
    exit "$1"
}
trap 'interrupt 143' TERM
trap 'interrupt 130' INT
trap 'interrupt 129' HUP
if [[ -n ${XTEST_TASK:-} ]]; then
    set -- sh scripts/task-lock.sh "$@"
fi
set -- "$image" "$@"
if [[ -t 0 && -t 1 ]]; then set -- -it "$@"; fi
mounts=()
if [[ -n ${CONTAINER_TEST_RESULTS_DIR:-} ]]; then
    mounts+=(--mount "type=bind,source=$CONTAINER_TEST_RESULTS_DIR,target=/test-results")
fi
if [[ -r /proc/$$/stat ]] && read -r startup_stat < "/proc/$$/stat"; then
    startup_stat=${startup_stat##*) }
    if read -r startup_state startup_parent _ <<< "$startup_stat" &&
        [[ -n $startup_parent && $startup_parent != "$parent_pid" ]]; then
        exit 143
    fi
fi
docker run --name "$name" --rm --pull=never --platform linux/amd64 \
    --network=host "${mounts[@]}" --env PWD=/workspace/starryos --env XTEST_TASK \
    --mount "type=bind,source=$PWD,target=/workspace/starryos" \
    --workdir /workspace/starryos "$@" <&0 &
docker_pid=$!
if [[ -n ${XTEST_CONTAINER_PARENT_PID:-} ]]; then
    watch_parent "$$" "$parent_pid" &
    watchdog_pid=$!
fi
status=0
wait "$docker_pid" || status=$?
docker_pid=
stop_watchdog
if (( status != 0 )); then
    stop_container
fi
exit "$status"
