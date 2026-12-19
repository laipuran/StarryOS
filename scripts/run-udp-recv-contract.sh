#!/usr/bin/env bash
set -euo pipefail
. "$(dirname "$0")/task-lock.sh"

arch=${1:?usage: run-udp-recv-contract.sh <la|rv> <musl|glibc>}
libc=${2:?usage: run-udp-recv-contract.sh <la|rv> <musl|glibc>}

if [[ "${SNAPSHOT:-}" != y ]]; then
    echo "Set SNAPSHOT=y; this regression must run on a QEMU snapshot" >&2
    exit 2
fi

case "$arch:$libc" in
    la:musl) compiler=loongarch64-linux-musl-gcc; image=${TEST_IMAGE_LA:-} ;;
    la:glibc) compiler=loongarch64-linux-gnu-gcc; image=${TEST_IMAGE_LA:-} ;;
    rv:musl) compiler=riscv64-linux-musl-gcc; image=${TEST_IMAGE:-} ;;
    rv:glibc) compiler=riscv64-linux-gnu-gcc; image=${TEST_IMAGE:-} ;;
    *) echo "Unsupported architecture/libc: $arch/$libc" >&2; exit 2 ;;
esac

if [[ -z "$image" || ! -f "$image" ]]; then
    echo "Set TEST_IMAGE_LA (LA) or TEST_IMAGE (RV) to an existing test image" >&2
    exit 2
fi

command -v "$compiler" >/dev/null
command -v timeout >/dev/null
command -v setsid >/dev/null
guest_timeout=${UDP_RECV_CONTRACT_TIMEOUT:-180s}
kill_after=${UDP_RECV_CONTRACT_KILL_AFTER:-5s}
mkdir -p "$PWD/target"
work_dir=$(mktemp -d "$PWD/target/udp recv contract.XXXXXX")
binary="$work_dir/udp_recv_contract"
dump="$work_dir/udp_recv_contract.dump"
log="$work_dir/udp_recv_contract.log"
normalized="$work_dir/udp_recv_contract.normalized"
working_image="$work_dir/test-image.img"
timeout_pgid_file="$work_dir/timeout.pgid"
guest_wrapper="$work_dir/run-udp-guest.sh"
prep_pgid_file="$work_dir/preparation.pgid"
timeout_job_pid=
timeout_owner_pid=
timeout_pgid=
timeout_group_start=
prep_job_pid=
prep_owner_pid=
prep_pgid=
prep_group_start=
source_identity_file="$work_dir/source.identity"
working_identity_file="$work_dir/working.identity"

proc_identity() {
    local line rest
    local -a fields
    [[ -r "/proc/$1/stat" ]] || return 1
    IFS= read -r line < "/proc/$1/stat" || return 1
    rest=${line##*) }
    read -r -a fields <<< "$rest"
    ((${#fields[@]} >= 20)) || return 1
    printf '%s %s %s\n' "${fields[0]}" "${fields[2]}" "${fields[19]}"
}

owned_group_alive() {
    local owner=$1 group=$2 start=$3 identity state actual_group actual_start
    [[ "$owner" =~ ^[1-9][0-9]*$ && "$owner" == "$group" &&
       "$group" != "$$" && "$start" =~ ^[1-9][0-9]*$ ]] || return 1
    identity=$(proc_identity "$owner") || return 1
    read -r state actual_group actual_start <<< "$identity"
    [[ "$state" != Z && "$actual_group" == "$group" &&
       "$actual_start" == "$start" ]]
}

stop_owned_group() {
    local owner=$1 group=$2 start=$3
    owned_group_alive "$owner" "$group" "$start" || return 0
    kill -TERM -- "-$group" 2>/dev/null || true
    for _ in {1..20}; do
        owned_group_alive "$owner" "$group" "$start" || return 0
        sleep 0.1
    done
    if owned_group_alive "$owner" "$group" "$start"; then
        kill -KILL -- "-$group" 2>/dev/null || true
    fi
    for _ in {1..20}; do
        owned_group_alive "$owner" "$group" "$start" || return 0
        sleep 0.1
    done
    echo "Owned process group did not stop: pgid=$group leader=$owner" >&2
    return 1
}

run_preparation() {
    local label=$1
    shift
    local status=0
    local -a identity

    : > "$prep_pgid_file"
    setsid --wait bash -c '
        pgid_file=$1
        shift
        IFS= read -r proc_line < "/proc/$$/stat" || exit 125
        proc_rest=${proc_line##*) }
        read -r -a proc_fields <<< "$proc_rest"
        ((${#proc_fields[@]} >= 20)) || exit 125
        process_group=${proc_fields[2]}
        process_start=${proc_fields[19]}
        [[ "$process_group" == "$$" ]] || exit 125
        printf "%s\n%s\n%s\n" "$$" "$process_group" "$process_start" > "$pgid_file"
        trap "" TERM INT HUP
        group_has_children() {
            local entry pid line rest state parent group
            for entry in /proc/[0-9]*/stat; do
                [[ -r "$entry" ]] || continue
                pid=${entry#/proc/}
                pid=${pid%/stat}
                [[ "$pid" == "$$" ]] && continue
                IFS= read -r line < "$entry" || continue
                rest=${line##*) }
                read -r state parent group _ <<< "$rest"
                [[ "$group" == "$$" && "$state" != Z ]] && return 0
            done
            return 1
        }
        signal_children() {
            local signal=$1 entry pid line rest state parent group
            for entry in /proc/[0-9]*/stat; do
                [[ -r "$entry" ]] || continue
                pid=${entry#/proc/}
                pid=${pid%/stat}
                [[ "$pid" == "$$" ]] && continue
                IFS= read -r line < "$entry" || continue
                rest=${line##*) }
                read -r state parent group _ <<< "$rest"
                [[ "$group" == "$$" && "$state" != Z ]] || continue
                kill -"$signal" "$pid" 2>/dev/null || true
            done
        }
        "$@" &
        command_pid=$!
        if wait "$command_pid"; then
            command_status=0
        else
            command_status=$?
        fi
        if group_has_children; then
            signal_children TERM
            for _ in {1..20}; do
                group_has_children || break
                sleep 0.1
            done
            if group_has_children; then
                signal_children KILL
            fi
            for _ in {1..20}; do
                group_has_children || break
                sleep 0.1
            done
            if group_has_children; then
                echo "Preparation command left live descendants" >&2
                exit 125
            fi
            echo "Preparation command left descendants; cleaned its process group" >&2
            exit 125
        fi
        exit "$command_status"
    ' udp-recv-preparation "$prep_pgid_file" "$@" &
    prep_job_pid=$!
    for _ in {1..100}; do
        [[ -s "$prep_pgid_file" ]] && break
        kill -0 "$prep_job_pid" 2>/dev/null || break
        sleep 0.01
    done
    if [[ ! -s "$prep_pgid_file" ]]; then
        echo "Preparation process group for $label did not report its identity" >&2
        return 1
    fi
    mapfile -t identity < "$prep_pgid_file"
    if ((${#identity[@]} != 3)) ||
       [[ ! "${identity[0]}" =~ ^[1-9][0-9]*$ ||
          "${identity[0]}" != "${identity[1]}" ||
          "${identity[1]}" == "$$" ||
          ! "${identity[2]}" =~ ^[1-9][0-9]*$ ]]; then
        echo "Invalid private preparation process group for $label" >&2
        return 1
    fi
    prep_owner_pid=${identity[0]}
    prep_pgid=${identity[1]}
    prep_group_start=${identity[2]}
    if wait "$prep_job_pid"; then
        status=0
    else
        status=$?
    fi
    prep_job_pid=
    prep_owner_pid=
    prep_pgid=
    prep_group_start=
    if [[ "$status" -ne 0 ]]; then
        echo "Preparation command $label failed (status=$status)" >&2
        return "$status"
    fi
}

cleanup() {
    local status=$?
    local -a identity
    trap - EXIT
    trap "" TERM INT HUP
    if [[ -n "$prep_job_pid" ]]; then
        if [[ -z "$prep_group_start" ]]; then
            for _ in {1..100}; do
                [[ -s "$prep_pgid_file" ]] && break
                sleep 0.01
            done
            if [[ -s "$prep_pgid_file" ]]; then
                mapfile -t identity < "$prep_pgid_file"
                if ((${#identity[@]} == 3)); then
                    prep_owner_pid=${identity[0]}
                    prep_pgid=${identity[1]}
                    prep_group_start=${identity[2]}
                fi
            fi
        fi
        if [[ -n "$prep_group_start" ]]; then
            stop_owned_group "$prep_owner_pid" "$prep_pgid" "$prep_group_start" ||
                status=1
        else
            kill -TERM "$prep_job_pid" 2>/dev/null || true
            sleep 0.2
            kill -KILL "$prep_job_pid" 2>/dev/null || true
        fi
        wait "$prep_job_pid" 2>/dev/null || true
        prep_job_pid=
        prep_owner_pid=
        prep_pgid=
        prep_group_start=
    fi
    if [[ -n "$timeout_job_pid" ]]; then
        if [[ -z "$timeout_group_start" ]]; then
            for _ in {1..100}; do
                [[ -s "$timeout_pgid_file" ]] && break
                sleep 0.01
            done
            if [[ -s "$timeout_pgid_file" ]]; then
                mapfile -t identity < "$timeout_pgid_file"
                if ((${#identity[@]} == 3)); then
                    timeout_owner_pid=${identity[0]}
                    timeout_pgid=${identity[1]}
                    timeout_group_start=${identity[2]}
                fi
            fi
        fi
        if [[ -n "$timeout_group_start" ]]; then
            stop_owned_group "$timeout_owner_pid" "$timeout_pgid" \
                "$timeout_group_start" || status=1
        else
            kill -TERM "$timeout_job_pid" 2>/dev/null || true
            sleep 0.2
            kill -KILL "$timeout_job_pid" 2>/dev/null || true
        fi
        wait "$timeout_job_pid" 2>/dev/null || true
        timeout_job_pid=
        timeout_owner_pid=
        timeout_pgid=
        timeout_group_start=
    fi
    rm -rf -- "$work_dir"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
trap 'exit 129' HUP
echo "Private work directory: $work_dir"
cat > "$guest_wrapper" <<'GUEST'
#!/usr/bin/env bash
set -o pipefail
hold_until_timeout_kill() {
    trap "" TERM
    while :; do sleep 3600; done
}
trap hold_until_timeout_kill TERM
TEST_OUTER_TIMEOUT=y sh scripts/test.sh "$1" "$2" 2>&1 |
    (trap "" TERM; exec tee "$UDP_RECV_CONTRACT_LOG")
GUEST
run_preparation chmod-guest-wrapper chmod +x "$guest_wrapper"

run_preparation source-stat stat -c '%d:%i' -- "$image" > "$source_identity_file"
IFS= read -r source_identity < "$source_identity_file"
run_preparation copy cp --reflink=auto --sparse=always -- "$image" "$working_image"
run_preparation working-stat stat -c '%d:%i' -- "$working_image" > "$working_identity_file"
IFS= read -r working_identity < "$working_identity_file"
if [[ "$source_identity" == "$working_identity" ]]; then
    echo "The temporary test image is not independent of its source: $image" >&2
    exit 1
fi
printf 'Private image copy: source=%s [%s], copy=%s [%s]\n' \
    "$image" "$source_identity" "$working_image" "$working_identity"

run_preparation compile "$compiler" -std=c11 -D_DEFAULT_SOURCE -Wall -Wextra -Werror -O2 -static -pthread \
    tests/udp_recv_contract.c -o "$binary"

test_path="/$libc/ltp/testcases/bin/udp_recv_contract"
run_preparation remove-old-test debugfs -w -R "rm $test_path" "$working_image" \
    >/dev/null 2>&1 || true
run_preparation inject-test-binary debugfs -w -R "write \"$binary\" $test_path" \
    "$working_image" >/dev/null
run_preparation verify-test-dump debugfs -R "dump $test_path \"$dump\"" \
    "$working_image" >/dev/null
if ! run_preparation compare-test-binary cmp -s "$binary" "$dump"; then
    echo "The regression binary in the private image copy did not match the compiled test" >&2
    exit 1
fi

filter="ltp:$libc:udp_recv_contract"
if [[ "$arch" = la ]]; then
    test_image_env=TEST_IMAGE_LA
else
    test_image_env=TEST_IMAGE
fi
echo "Running filtered test with timeout $guest_timeout (TERM, then KILL after $kill_after)"
env "$test_image_env=$working_image" TEST_ONLY="$filter" \
    UDP_RECV_CONTRACT_LOG="$log" \
    setsid --wait bash -c '
        pgid_file=$1
        kill_after=$2
        guest_timeout=$3
        guest_wrapper=$4
        arch=$5
        filter=$6
        IFS= read -r proc_line < "/proc/$$/stat" || exit 125
        proc_rest=${proc_line##*) }
        read -r -a proc_fields <<< "$proc_rest"
        ((${#proc_fields[@]} >= 20)) || exit 125
        process_group=${proc_fields[2]}
        process_start=${proc_fields[19]}
        [[ "$process_group" == "$$" ]] || exit 125
        printf "%s\n%s\n%s\n" "$$" "$process_group" "$process_start" > "$pgid_file"
        trap "" TERM INT HUP
        group_has_children() {
            local entry pid line rest state parent group
            for entry in /proc/[0-9]*/stat; do
                [[ -r "$entry" ]] || continue
                pid=${entry#/proc/}
                pid=${pid%/stat}
                [[ "$pid" == "$$" ]] && continue
                IFS= read -r line < "$entry" || continue
                rest=${line##*) }
                read -r state parent group _ <<< "$rest"
                [[ "$group" == "$$" && "$state" != Z ]] && return 0
            done
            return 1
        }
        signal_children() {
            local signal=$1 entry pid line rest state parent group
            for entry in /proc/[0-9]*/stat; do
                [[ -r "$entry" ]] || continue
                pid=${entry#/proc/}
                pid=${pid%/stat}
                [[ "$pid" == "$$" ]] && continue
                IFS= read -r line < "$entry" || continue
                rest=${line##*) }
                read -r state parent group _ <<< "$rest"
                [[ "$group" == "$$" && "$state" != Z ]] || continue
                kill -"$signal" "$pid" 2>/dev/null || true
            done
        }
        timeout --foreground --signal=TERM --kill-after="$kill_after" \
            "$guest_timeout" bash "$guest_wrapper" "$arch" "$filter" &
        timeout_pid=$!
        if wait "$timeout_pid"; then
            run_status=0
        else
            run_status=$?
        fi
        if group_has_children; then
            echo "Guest process group retained descendants after timeout command; cleaning them" >&2
            signal_children TERM
            for _ in {1..20}; do
                group_has_children || break
                sleep 0.1
            done
            if group_has_children; then
                signal_children KILL
            fi
            for _ in {1..20}; do
                group_has_children || break
                sleep 0.1
            done
            if group_has_children; then
                echo "Guest process group did not become empty" >&2
                exit 125
            fi
            [[ "$run_status" -ne 0 ]] || run_status=125
        fi
        exit "$run_status"
    ' udp-recv-supervisor "$timeout_pgid_file" "$kill_after" \
    "$guest_timeout" "$guest_wrapper" "$arch" "$filter" &
timeout_job_pid=$!
for _ in {1..100}; do
    [[ -s "$timeout_pgid_file" ]] && break
    kill -0 "$timeout_job_pid" 2>/dev/null || break
    sleep 0.01
done
if [[ ! -s "$timeout_pgid_file" ]]; then
    echo "The timeout process group did not report its identity" >&2
    exit 1
fi
mapfile -t timeout_identity < "$timeout_pgid_file"
if ((${#timeout_identity[@]} != 3)) ||
   [[ ! "${timeout_identity[0]}" =~ ^[1-9][0-9]*$ ||
      "${timeout_identity[0]}" != "${timeout_identity[1]}" ||
      "${timeout_identity[1]}" == "$$" ||
      ! "${timeout_identity[2]}" =~ ^[1-9][0-9]*$ ]]; then
    echo "Invalid private timeout process group" >&2
    exit 1
fi
timeout_owner_pid=${timeout_identity[0]}
timeout_pgid=${timeout_identity[1]}
timeout_group_start=${timeout_identity[2]}
set +e
wait "$timeout_job_pid"
run_status=$?
timeout_job_pid=
timeout_owner_pid=
timeout_pgid=
timeout_group_start=
set -e
if [[ "$run_status" -eq 124 || "$run_status" -eq 137 ]]; then
    echo "The filtered guest test timed out (timeout=$run_status)" >&2
    exit 1
fi
if [[ "$run_status" -ne 0 ]]; then
    echo "The filtered test failed (status=$run_status)" >&2
    exit 1
fi
sed -E $'s/\033\\[[0-9;?]*[[:alpha:]]//g; s/\r//g' "$log" > "$normalized"

expected_markers=(
    "PASS unbound nonblocking read returns EAGAIN"
    "PASS unbound nonblocking recv returns EAGAIN"
    "PASS unbound nonblocking recvfrom returns EAGAIN"
    "PASS unbound recv is observed sleeping before shutdown"
    "PASS unbound UDP shutdown returns ENOTCONN"
    "PASS failed unbound shutdown wakes blocked recv with EOF"
    "PASS failed unbound shutdown allows POLLOUT after bind"
    "PASS failed unbound shutdown preserves data queued after bind"
    "PASS blocked recv retains shutdown EOF across bind and preserves later datagram"
    "PASS shutdown EOF recvfrom preserves address sentinel and sets length zero"
    "PASS shutdown EOF recvmsg preserves name sentinel and sets length zero"
    "PASS blocking read is observed sleeping in /proc before bind"
    "PASS blocking read wakes when another thread binds then receives"
    "PASS connected read is observed sleeping before reconnect"
    "PASS connected read wakes for the new peer after reconnect"
    "PASS reconnect preserves datagram queued from former peer"
    "PASS reconnect filters subsequent datagrams from former peer"
    "PASS unconnected read"
    "PASS unconnected recv"
    "PASS unconnected recvfrom returns source"
    "PASS zero-length recvfrom returns zero with source address"
    "PASS zero-length recvmsg returns source address"
    "PASS short recv buffer returns copied length"
    "PASS MSG_TRUNC returns original datagram length"
    "PASS zero-capacity recvfrom returns zero and consumes datagram"
    "PASS zero-capacity MSG_TRUNC returns original length"
    "PASS zero-capacity recvmsg returns zero and reports source address"
    "PASS nonblocking empty receive returns EAGAIN/EWOULDBLOCK"
    "PASS connected peer packet survives 300 foreign datagrams"
    "PASS connected poll ignores independent wrong-peer packet"
    "PASS connected recv ignores independent wrong-peer packet"
    "PASS connected poll reports matching peer"
    "PASS connected recvfrom returns connected peer source"
    "PASS connected read receives matching peer"
    "PASS connected recv receives matching peer"
    "PASS epoll ignores wrong peer and returns matching data.fd"
    "PASS MSG_PEEK returns matching packet after wrong-source send"
    "PASS receive after MSG_PEEK consumes matching packet"
)
for marker in "${expected_markers[@]}"; do
    count=$(grep -Fxc -- "$marker" "$normalized" || true)
    if [[ "$count" -ne 1 ]]; then
        echo "Expected exactly one user-visible marker: $marker (found $count)" >&2
        exit 1
    fi
done

case_end="END LTP CASE udp_recv_contract : 0"
case_end_count=$(grep -Fxc -- "$case_end" "$normalized" || true)
case_count=$(grep -Ec '^END LTP CASE udp_recv_contract : [0-9]+$' "$normalized" || true)
if [[ "$case_end_count" -ne 1 || "$case_count" -ne 1 ]] ||
   grep -Eq '(^|[[:space:]])(TFAIL|TBROK)(:|[[:space:]])|FAIL:' "$normalized"; then
    echo "The guest did not report one clean udp_recv_contract case" >&2
    exit 1
fi
echo "VERIFIED: ${#expected_markers[@]} expected PASS markers and $case_end"
