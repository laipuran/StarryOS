#!/usr/bin/env bash
set -euo pipefail

arch=${1:?usage: test-udp-recv-runner-timeout.sh <la|rv> <musl|glibc> <image>}
libc=${2:?missing libc}
image=${3:?missing source image}
case "$arch:$libc" in
    la:musl) image_env=TEST_IMAGE_LA; compiler=loongarch64-linux-musl-gcc ;;
    la:glibc) image_env=TEST_IMAGE_LA; compiler=loongarch64-linux-gnu-gcc ;;
    rv:musl) image_env=TEST_IMAGE; compiler=riscv64-linux-musl-gcc ;;
    rv:glibc) image_env=TEST_IMAGE; compiler=riscv64-linux-gnu-gcc ;;
    *) echo "Unsupported architecture/libc: $arch/$libc" >&2; exit 2 ;;
esac

repo_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_dir"
image=$(realpath -- "$image")
[[ -f "$image" ]] || { echo "Missing source image: $image" >&2; exit 2; }
real_cp=$(command -v cp)
real_stat=$(command -v stat)
real_debugfs=$(command -v debugfs)
real_cmp=$(command -v cmp)
image_size=$(stat -c '%s' -- "$image")
if [[ "$image_size" -ne 67108864 ]]; then
    echo "Runner boundary test requires a private 64 MiB source image (size=$image_size)" >&2
    exit 2
fi
command -v sha256sum >/dev/null
real_compiler=$(command -v "$compiler")

mkdir -p target
probe_dir=$(mktemp -d "target/udp recv timeout probe.XXXXXX")
foreign_dir=${UDP_RECV_TEST_FOREIGN_DIR:-"target/udp recv contract.concurrent.$BASHPID"}
foreign_ready="$probe_dir/foreign-ready"
pid_file="$probe_dir/timeout-pids"
external_pid_file="$probe_dir/external-pids"
timeout_log="$probe_dir/timeout.log"
external_log="$probe_dir/external.log"
fake_bin="$probe_dir/bin"
timeout_group=
timeout_just_pid=
timeout_child_pid=
timeout_workdir=
external_runner_pid=
external_group=
external_just_pid=
external_child_pid=
external_workdir=
foreign_dir_owned=0
preexisting_dir=
preexisting_dir_owned=0
foreign_owner_pid=
mkdir -p "$fake_bin"

proc_state() {
    local line rest
    [[ -r "/proc/$1/stat" ]] || return 1
    IFS= read -r line < "/proc/$1/stat" || return 1
    rest=${line##*) }
    printf '%s' "${rest%% *}"
}

proc_group() {
    local line rest state parent group
    [[ -r "/proc/$1/stat" ]] || return 1
    IFS= read -r line < "/proc/$1/stat" || return 1
    rest=${line##*) }
    read -r state parent group _ <<< "$rest"
    printf '%s' "$group"
}

group_has_live_process() {
    local group=$1
    ps -eo pgid=,stat= |
        awk -v expected="$group" \
            '$1 == expected && substr($2, 1, 1) != "Z" { live=1 }
             END { exit !live }'
}

stop_group() {
    local group=$1; shift
    local pid owned=0
    [[ "$group" =~ ^[1-9][0-9]*$ ]] || return 0
    for pid in "$@"; do
        if [[ "$(proc_group "$pid" 2>/dev/null || true)" == "$group" ]]; then
            owned=1
            break
        fi
    done
    ((owned)) || return 0
    kill -TERM -- "-$group" 2>/dev/null || true
    for _ in {1..20}; do
        group_has_live_process "$group" || return 0
        sleep 0.1
    done
    kill -KILL -- "-$group" 2>/dev/null || true
}

runner_workdir() {
    local line
    line=$(grep -F 'Private work directory:' "$1" | head -n 1 || true)
    if [[ -n "$line" ]]; then
        printf '%s' "${line#*Private work directory: }"
        return
    fi
    line=$(grep -F 'Private image copy:' "$1" | head -n 1 || true)
    line=${line#* copy=}
    line=${line% \[*}
    printf '%s' "${line%/test-image.img}"
}

assert_group_stopped() {
    local group=$1 label=$2
    for _ in {1..30}; do
        group_has_live_process "$group" || return 0
        sleep 0.1
    done
    echo "$label process group remains live: pgid=$group" >&2
    return 1
}

cleanup() {
    local status=$?
    trap - EXIT TERM INT HUP
    if [[ -n "$external_runner_pid" ]]; then
        kill -TERM "$external_runner_pid" 2>/dev/null || true
        for _ in {1..30}; do
            state=$(proc_state "$external_runner_pid" 2>/dev/null || true)
            [[ -z "$state" || "$state" == Z ]] && break
            sleep 0.1
        done
        if [[ -n "$state" && "$state" != Z ]]; then
            kill -KILL "$external_runner_pid" 2>/dev/null || true
        fi
        wait "$external_runner_pid" 2>/dev/null || true
    fi
    [[ -z "$timeout_group" ]] ||
        stop_group "$timeout_group" "$timeout_just_pid" "$timeout_child_pid"
    [[ -z "$external_group" ]] ||
        stop_group "$external_group" "$external_just_pid" "$external_child_pid"
    [[ -z "$timeout_workdir" || ! -d "$timeout_workdir" ]] ||
        rm -rf -- "$timeout_workdir"
    [[ -z "$external_workdir" || ! -d "$external_workdir" ]] ||
        rm -rf -- "$external_workdir"
    if [[ ! -d "$foreign_dir" ]]; then
        echo "FAIL: a concurrent runner directory disappeared: $foreign_dir" >&2
        status=1
    fi
    if [[ -n "$foreign_owner_pid" ]]; then
        kill -TERM "$foreign_owner_pid" 2>/dev/null || true
        wait "$foreign_owner_pid" 2>/dev/null || true
        foreign_owner_pid=
    fi
    if ((foreign_dir_owned)); then
        if ! rmdir -- "$foreign_dir"; then
            echo "Could not remove the foreign directory created by this test: $foreign_dir" >&2
            status=1
        fi
        foreign_dir_owned=0
    fi
    if ((preexisting_dir_owned)); then
        rmdir -- "$preexisting_dir" 2>/dev/null || true
        preexisting_dir_owned=0
    fi
    rm -rf -- "$probe_dir"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
trap 'exit 129' HUP
if [[ -z "${UDP_RECV_TEST_FOREIGN_DIR:-}" ]]; then
    preexisting_dir=$(mktemp -d "target/udp recv contract.preexisting.XXXXXX")
    preexisting_dir_owned=1
    set +e
    UDP_RECV_TEST_FOREIGN_DIR="$preexisting_dir" \
        bash "$repo_dir/tests/test-udp-recv-runner-timeout.sh" \
            "$arch" "$libc" "$image" >"$probe_dir/preexisting.log" 2>&1
    preexisting_status=$?
    set -e
    if [[ "$preexisting_status" -ne 1 || ! -d "$preexisting_dir" ]] ||
       [[ -n "$(find "$preexisting_dir" -mindepth 1 -print -quit)" ]] ||
       ! grep -Fq 'Refusing to reuse concurrent-runner path:' \
           "$probe_dir/preexisting.log"; then
        cat "$probe_dir/preexisting.log" >&2
        echo "Runner boundary test did not preserve a pre-existing empty directory" >&2
        exit 1
    fi
    rmdir -- "$preexisting_dir"
    preexisting_dir_owned=0
    echo "PASS pre-existing empty foreign directory was preserved"
fi

if [[ -e "$foreign_dir" ]]; then
    echo "Refusing to reuse concurrent-runner path: $foreign_dir" >&2
    exit 1
fi
if ! mkdir -- "$foreign_dir"; then
    echo "Could not create concurrent-runner directory: $foreign_dir" >&2
    exit 1
fi
foreign_dir_owned=1
(
    : > "$foreign_ready"
    owner_sleep_pid=
    stop_owner() {
        trap - TERM INT
        [[ -z "$owner_sleep_pid" ]] || kill "$owner_sleep_pid" 2>/dev/null || true
        [[ -z "$owner_sleep_pid" ]] || wait "$owner_sleep_pid" 2>/dev/null || true
        exit 0
    }
    trap stop_owner TERM INT
    while :; do
        sleep 1 &
        owner_sleep_pid=$!
        wait "$owner_sleep_pid" || true
        owner_sleep_pid=
    done
) &
foreign_owner_pid=$!
for _ in {1..100}; do
    [[ -e "$foreign_ready" ]] && break
    sleep 0.01
done
[[ -e "$foreign_ready" && -d "$foreign_dir" ]] || {
    echo "Concurrent directory owner did not become ready" >&2
    exit 1
}

cat > "$fake_bin/block-preparation" <<'BLOCKED_PREPARATION'
#!/usr/bin/env bash
set -euo pipefail
phase=$1
[[ "${UDP_RECV_TERM_PHASE:-}" == "$phase" ]] || exit 1
trap '' TERM
(
    trap '' TERM
    exec sleep 300
) &
child_pid=$!
process_group=$(ps -o pgid= -p "$$" | tr -d '[:space:]')
printf '%s\n%s\n%s\n' "$$" "$child_pid" "$process_group" \
    > "$UDP_RECV_PREP_PIDFILE"
wait "$child_pid"
BLOCKED_PREPARATION

cat > "$fake_bin/stat" <<'BLOCKED_STAT'
#!/usr/bin/env bash
set -euo pipefail
if "$UDP_RECV_BLOCKER" stat; then
    exit 0
fi
exec "$UDP_RECV_REAL_STAT" "$@"
BLOCKED_STAT
cat > "$fake_bin/debugfs" <<'BLOCKED_DEBUGFS'
#!/usr/bin/env bash
set -euo pipefail
if "$UDP_RECV_BLOCKER" debugfs; then
    exit 0
fi
exec "$UDP_RECV_REAL_DEBUGFS" "$@"
BLOCKED_DEBUGFS
cat > "$fake_bin/cmp" <<'BLOCKED_CMP'
#!/usr/bin/env bash
set -euo pipefail
if "$UDP_RECV_BLOCKER" cmp; then
    exit 0
fi
exec "$UDP_RECV_REAL_CMP" "$@"
BLOCKED_CMP

chmod +x "$fake_bin/block-preparation" "$fake_bin/stat" \
    "$fake_bin/debugfs" "$fake_bin/cmp"
cat > "$fake_bin/just" <<'BLOCKED_JUST'
#!/usr/bin/env bash
set -euo pipefail
if [[ "${UDP_RECV_JUST_MODE:-block}" == success ]]; then
    exit 0
fi
trap 'exit 0' TERM
(
    trap '' TERM
    exec sleep 300
) &
child_pid=$!
process_group=$(ps -o pgid= -p "$$" | tr -d '[:space:]')
printf '%s\n%s\n%s\n' "$$" "$child_pid" "$process_group" \
    > "$UDP_RECV_TIMEOUT_PIDFILE"
wait "$child_pid"
BLOCKED_JUST
cat > "$fake_bin/cp" <<'BLOCKED_CP'
#!/usr/bin/env bash
set -euo pipefail
if [[ "${UDP_RECV_TERM_PHASE:-}" != copy ]]; then
    exec "$UDP_RECV_REAL_CP" "$@"
fi
trap '' TERM
(
    trap '' TERM
    exec sleep 300
) &
child_pid=$!
process_group=$(ps -o pgid= -p "$$" | tr -d '[:space:]')
printf '%s\n%s\n%s\n' "$$" "$child_pid" "$process_group" \
    > "$UDP_RECV_PREP_PIDFILE"
wait "$child_pid"
BLOCKED_CP
cat > "$fake_bin/$compiler" <<'SLOW_COMPILER'
#!/usr/bin/env bash
set -euo pipefail
if [[ "${UDP_RECV_TERM_PHASE:-}" == compile ]]; then
    trap '' TERM
    (
        trap '' TERM
        exec sleep 300
    ) &
    child_pid=$!
    process_group=$(ps -o pgid= -p "$$" | tr -d '[:space:]')
    printf '%s\n%s\n%s\n' "$$" "$child_pid" "$process_group" \
        > "$UDP_RECV_PREP_PIDFILE"
    wait "$child_pid"
fi
if [[ "${UDP_RECV_SLOW_COMPILE:-0}" == 1 ]]; then
    sleep 13
fi
exec "$UDP_RECV_REAL_COMPILER" "$@"
SLOW_COMPILER
chmod +x "$fake_bin/just" "$fake_bin/cp" "$fake_bin/$compiler"
source_identity=$(stat -c '%d:%i:%s:%Y' -- "$image")
source_sha256=$(sha256sum -- "$image" | awk '{print $1}')

run_post_wait_cleanup_case() {
    local log="$probe_dir/post-wait-cleanup.log"
    local status=0 workdir state
    set +e
    timeout --signal=TERM --kill-after=2s 35s \
        env PATH="$fake_bin:$PATH" SNAPSHOT=y "$image_env=$image" \
            UDP_RECV_JUST_MODE=success UDP_RECV_CONTRACT_TIMEOUT=60s \
            UDP_RECV_REAL_COMPILER="$real_compiler" \
            UDP_RECV_REAL_CP="$real_cp" UDP_RECV_REAL_STAT="$real_stat" \
            UDP_RECV_REAL_DEBUGFS="$real_debugfs" UDP_RECV_REAL_CMP="$real_cmp" \
            UDP_RECV_BLOCKER="$fake_bin/block-preparation" \
            bash scripts/run-udp-recv-contract.sh "$arch" "$libc" \
            >"$log" 2>&1
    status=$?
    set -e
    workdir=$(runner_workdir "$log")
    if [[ "$status" -ne 1 || -z "$workdir" || -e "$workdir" ]] ||
       ! grep -Fq 'Expected exactly one user-visible marker:' "$log"; then
        cat "$log" >&2
        echo "Post-wait failure did not clean only its finished run resources" >&2
        exit 1
    fi
    state=$(proc_state "$foreign_owner_pid" 2>/dev/null || true)
    if [[ -z "$state" || "$state" == Z ]]; then
        echo "Post-wait cleanup stopped the unrelated live process" >&2
        exit 1
    fi
    echo "PASS post-wait failure removed its work directory without signaling the unrelated process"
}
run_post_wait_cleanup_case
set +e
timeout --signal=TERM --kill-after=2s 35s \
    env PATH="$fake_bin:$PATH" SNAPSHOT=y "$image_env=$image" \
        UDP_RECV_CONTRACT_TIMEOUT=1s UDP_RECV_CONTRACT_KILL_AFTER=1s \
        UDP_RECV_TIMEOUT_PIDFILE="$pid_file" \
        UDP_RECV_SLOW_COMPILE=1 UDP_RECV_REAL_COMPILER="$real_compiler" \
        UDP_RECV_REAL_CP="$real_cp" UDP_RECV_REAL_STAT="$real_stat" \
        UDP_RECV_REAL_DEBUGFS="$real_debugfs" UDP_RECV_REAL_CMP="$real_cmp" \
        UDP_RECV_BLOCKER="$fake_bin/block-preparation" \
        bash scripts/run-udp-recv-contract.sh "$arch" "$libc" \
        >"$timeout_log" 2>&1
runner_status=$?
set -e
if [[ "$runner_status" -eq 0 || "$runner_status" -eq 124 ||
      "$runner_status" -eq 137 ]] ||
   ! grep -Fq 'filtered guest test timed out' "$timeout_log"; then
    cat "$timeout_log" >&2
    echo "Runner did not report its bounded timeout (status=$runner_status)" >&2
    exit 1
fi
if [[ ! -s "$pid_file" ]]; then
    cat "$timeout_log" >&2
    echo 'The deliberately blocked just process did not start' >&2
    exit 1
fi
mapfile -t timeout_info < "$pid_file"
if ((${#timeout_info[@]} != 3)) ||
   [[ ! "${timeout_info[2]}" =~ ^[1-9][0-9]*$ ]]; then
    echo "Expected just, pipe-holder, and process-group IDs" >&2
    exit 1
fi
timeout_just_pid=${timeout_info[0]}
timeout_child_pid=${timeout_info[1]}
timeout_group=${timeout_info[2]}
timeout_workdir=$(runner_workdir "$timeout_log")
if [[ -z "$timeout_workdir" || -e "$timeout_workdir" ]]; then
    echo "Timed-out runner did not remove its exact private directory: $timeout_workdir" >&2
    exit 1
fi
assert_group_stopped "$timeout_group" "Timed-out fake QEMU/just" || exit 1
[[ -d "$foreign_dir" ]] || {
    echo "Timed-out runner removed the concurrent directory: $foreign_dir" >&2
    exit 1
}
echo "PASS guest timeout cleaned only its owned process group and image after >12s preparation"
grep -F 'filtered guest test timed out' "$timeout_log"
timeout_group=
timeout_just_pid=
timeout_child_pid=

run_preparation_term_case() {
    local phase=$1 pid_file="$probe_dir/preparation-$1-pids"
    local log="$probe_dir/preparation-$1.log" state status
    rm -f -- "$pid_file"
    UDP_RECV_TERM_PHASE="$phase" UDP_RECV_PREP_PIDFILE="$pid_file" \
        UDP_RECV_BLOCKER="$fake_bin/block-preparation" \
        UDP_RECV_REAL_STAT="$real_stat" UDP_RECV_REAL_DEBUGFS="$real_debugfs" \
        UDP_RECV_REAL_CMP="$real_cmp" \
        env PATH="$fake_bin:$PATH" SNAPSHOT=y "$image_env=$image" \
            UDP_RECV_REAL_COMPILER="$real_compiler" \
            UDP_RECV_REAL_CP="$real_cp" \
            bash scripts/run-udp-recv-contract.sh "$arch" "$libc" \
            >"$log" 2>&1 &
    external_runner_pid=$!
    for _ in {1..500}; do
        [[ -s "$pid_file" ]] && break
        state=$(proc_state "$external_runner_pid" 2>/dev/null || true)
        [[ -z "$state" || "$state" == Z ]] && break
        sleep 0.01
    done
    if [[ ! -s "$pid_file" ]]; then
        cat "$log" >&2
        echo "Runner did not reach $phase preparation" >&2
        exit 1
    fi
    mapfile -t external_info < "$pid_file"
    if ((${#external_info[@]} != 3)) ||
       [[ ! "${external_info[2]}" =~ ^[1-9][0-9]*$ ||
          "$(proc_group "${external_info[0]}" 2>/dev/null || true)" != "${external_info[2]}" ||
          "$(proc_group "${external_info[1]}" 2>/dev/null || true)" != "${external_info[2]}" ]]; then
        echo "Invalid owned preparation process group for $phase" >&2
        exit 1
    fi
    external_just_pid=${external_info[0]}
    external_child_pid=${external_info[1]}
    external_group=${external_info[2]}
    external_workdir=$(runner_workdir "$log")
    if [[ -z "$external_workdir" || ! -d "$external_workdir" ]]; then
        echo "Runner preparation work directory was not observable for $phase" >&2
        exit 1
    fi
    kill -TERM "$external_runner_pid"
    for _ in {1..50}; do
        state=$(proc_state "$external_runner_pid" 2>/dev/null || true)
        [[ -z "$state" || "$state" == Z ]] && break
        sleep 0.1
    done
    if [[ -n "$state" && "$state" != Z ]]; then
        cat "$log" >&2
        echo "TERM did not stop $phase-preparation runner within 5s" >&2
        exit 1
    fi
    set +e
    wait "$external_runner_pid"
    status=$?
    set -e
    external_runner_pid=
    if [[ "$status" -ne 143 ]]; then
        cat "$log" >&2
        echo "$phase-preparation runner status was $status, expected 143" >&2
        exit 1
    fi
    assert_group_stopped "$external_group" "$phase-preparation" || exit 1
    if [[ -e "$external_workdir" ]]; then
        echo "$phase-preparation runner retained its private work directory" >&2
        exit 1
    fi
    [[ -d "$foreign_dir" ]] || {
        echo "$phase-preparation cleanup removed the unrelated foreign directory" >&2
        exit 1
    }
    state=$(proc_state "$foreign_owner_pid" 2>/dev/null || true)
    if [[ -z "$state" || "$state" == Z ]]; then
        echo "$phase-preparation cleanup stopped the unrelated foreign owner" >&2
        exit 1
    fi
    printf 'PASS TERM during %s preparation stopped only its owned process group and removed its work directory\n' "$phase"
    external_group=
    external_just_pid=
    external_child_pid=
    external_workdir=
}
run_preparation_term_case copy
run_preparation_term_case compile
run_preparation_term_case stat
run_preparation_term_case debugfs
run_preparation_term_case cmp

UDP_RECV_CONTRACT_TIMEOUT=60s UDP_RECV_CONTRACT_KILL_AFTER=1s \
    UDP_RECV_TIMEOUT_PIDFILE="$external_pid_file" \
    env PATH="$fake_bin:$PATH" SNAPSHOT=y "$image_env=$image" \
        UDP_RECV_REAL_COMPILER="$real_compiler" UDP_RECV_REAL_CP="$real_cp" \
        UDP_RECV_REAL_STAT="$real_stat" UDP_RECV_REAL_DEBUGFS="$real_debugfs" \
        UDP_RECV_REAL_CMP="$real_cmp" UDP_RECV_BLOCKER="$fake_bin/block-preparation" \
        bash scripts/run-udp-recv-contract.sh "$arch" "$libc" \
        >"$external_log" 2>&1 &
external_runner_pid=$!
for _ in {1..300}; do
    [[ -s "$external_pid_file" ]] && break
    state=$(proc_state "$external_runner_pid" 2>/dev/null || true)
    [[ -z "$state" || "$state" == Z ]] && break
    sleep 0.1
done
if [[ ! -s "$external_pid_file" ]]; then
    cat "$external_log" >&2
    echo "External-termination runner did not start its fake QEMU (pid=$external_runner_pid)" >&2
    exit 1
fi
mapfile -t external_info < "$external_pid_file"
if ((${#external_info[@]} != 3)) ||
   [[ ! "${external_info[2]}" =~ ^[1-9][0-9]*$ ]]; then
    echo "Expected external-run just, child, and process-group IDs" >&2
    exit 1
fi
external_just_pid=${external_info[0]}
external_child_pid=${external_info[1]}
external_group=${external_info[2]}
external_workdir=$(runner_workdir "$external_log")
kill -TERM "$external_runner_pid"
for _ in {1..30}; do
    state=$(proc_state "$external_runner_pid" 2>/dev/null || true)
    [[ -z "$state" || "$state" == Z ]] && break
    sleep 0.1
done
if [[ -n "$state" && "$state" != Z ]]; then
    cat "$external_log" >&2
    echo "TERM did not stop runner pid=$external_runner_pid within 3s" >&2
    exit 1
fi

set +e
wait "$external_runner_pid"
external_status=$?
set -e
external_runner_pid=
if [[ "$external_status" -ne 143 ]]; then
    cat "$external_log" >&2
    echo "Runner TERM status was $external_status, expected 143" >&2
    exit 1
fi
assert_group_stopped "$external_group" "Externally terminated fake QEMU/just" || exit 1
if [[ -z "$external_workdir" || -e "$external_workdir" ]]; then
    echo "Externally terminated runner did not remove its exact private directory: $external_workdir" >&2
    exit 1
fi
[[ -d "$foreign_dir" ]] || {
    echo "Externally terminated runner removed the concurrent directory: $foreign_dir" >&2
    exit 1
}
external_group=
external_just_pid=
external_child_pid=

after_identity=$(stat -c '%d:%i:%s:%Y' -- "$image")
after_sha256=$(sha256sum -- "$image" | awk '{print $1}')
if [[ "$source_identity" != "$after_identity" ]]; then
    echo "Runner modified its source image identity: before=$source_identity after=$after_identity" >&2
    exit 1
fi
if [[ "$source_sha256" != "$after_sha256" ]]; then
    echo "Runner modified its source image content: before=$source_sha256 after=$after_sha256" >&2
    exit 1
fi
echo "PASS source image SHA-256 unchanged: $source_sha256"
echo "PASS TERM to the runner alone stopped/waited for its fake QEMU process group, removed its private image, and preserved the concurrent directory"
