#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
image=starryos-dev:20260510
if [[ ${1:-} == --print-image ]]; then echo "$image"; exit; fi
if [[ $# == 0 ]]; then set -- bash; fi
name="starryos-dev-$$-$RANDOM"
docker_pid=
stop_container() {
    docker stop --timeout 5 "$name" >/dev/null 2>&1 \
        || docker rm --force "$name" >/dev/null 2>&1 || true
}
interrupt() {
    trap '' INT TERM HUP
    stop_container
    if [[ -n $docker_pid ]]; then
        kill -TERM "$docker_pid" 2>/dev/null || true
        sleep 1
        kill -KILL "$docker_pid" 2>/dev/null || true
        wait "$docker_pid" 2>/dev/null || true
    fi
    # The client may have created the container during shutdown.
    stop_container
    exit "$1"
}
trap 'interrupt 143' TERM
trap 'interrupt 130' INT
trap 'interrupt 129' HUP
if [[ -n ${XTEST_TASK:-} ]]; then
    set -- python3 -B scripts/task_lock.py "$@"
fi
set -- "$image" "$@"
if [[ -t 0 && -t 1 ]]; then set -- -it "$@"; fi
mounts=()
if [[ -n ${CONTAINER_TEST_RESULTS_DIR:-} ]]; then
    mounts+=(--mount "type=bind,source=$CONTAINER_TEST_RESULTS_DIR,target=/test-results")
fi
docker run --name "$name" --rm --pull=never --platform linux/amd64 \
    --network=host "${mounts[@]}" --env PWD=/workspace/starryos --env XTEST_TASK \
    --mount "type=bind,source=$PWD,target=/workspace/starryos" \
    --workdir /workspace/starryos "$@" <&0 &
docker_pid=$!
wait "$docker_pid"
