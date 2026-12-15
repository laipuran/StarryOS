#!/usr/bin/env bash
set -euo pipefail

arch=${1:?usage: run-contest.sh <rv|la> <kernel-image> <test-image> [snapshot]}
kernel=${2:?missing kernel image}
test_image=${3:?missing test image}
snapshot=${4:-y}
memory=${MEM:-1G}
cpus=${SMP:-1}

if [[ "${CI_TEST:-n}" = y ]]; then
    console_args=(-display none -monitor none -serial tcp::4444,server=on)
else
    console_args=(-nographic)
fi

if [[ ! -f "$kernel" ]]; then
    echo "Kernel image not found: $kernel" >&2
    exit 1
fi
if [[ ! -f "$test_image" ]]; then
    echo "Test image not found: $test_image" >&2
    echo "Prepare it with: sh scripts/fetch-test-images.sh $arch" >&2
    exit 1
fi

test_selector=${TEST_SHARD:-${TEST_ONLY:-}}
test_filter=${test_selector#musl:}
test_filter=${test_filter#glibc:}
vfat_fixture_dir=
unix_fixture_dir=
vfat_disk=
test_image_for_qemu=$test_image
qemu_pid=
guest_status_log=

cleanup_fixtures() {
    local status=$?
    trap - EXIT
    trap '' INT TERM HUP
    if [[ -n "$qemu_pid" ]]; then
        kill -TERM "$qemu_pid" 2>/dev/null || true
        wait "$qemu_pid" 2>/dev/null || true
    fi
    if [[ -n "$vfat_fixture_dir" ]]; then
        rm -rf -- "$vfat_fixture_dir"
    fi
    if [[ -n "$unix_fixture_dir" ]]; then
        rm -rf -- "$unix_fixture_dir"
    fi
    exit "$status"
}

terminate_qemu() {
    local signal=$1
    local status=$2
    trap '' INT TERM HUP
    if [[ -n "$qemu_pid" ]]; then
        kill -s "$signal" "$qemu_pid" 2>/dev/null || true
        wait "$qemu_pid" 2>/dev/null || true
        qemu_pid=
    fi
    exit "$status"
}

if [[ "$test_filter" = basic_testcode.sh && ( "$arch" = rv || "$arch" = la ) ]] ||
   [[ "$arch" = la && "${RUN_MODE:-}" = test && -z "$test_filter" ]]; then
    script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
    repo_dir=$(dirname -- "$script_dir")
    vfat_test_libc=glibc
    case "$test_selector" in
        musl:*) vfat_test_libc=musl ;;
        glibc:*) vfat_test_libc=glibc ;;
    esac
    mkdir -p "$repo_dir/target/local-tests"
    vfat_fixture_dir=$(mktemp -d "$repo_dir/target/local-tests/vfat-mount.XXXXXX")
    trap cleanup_fixtures EXIT
    trap 'terminate_qemu INT 130' INT
    trap 'terminate_qemu TERM 143' TERM
    trap 'terminate_qemu HUP 129' HUP
    vfat_disk="$vfat_fixture_dir/vda.img"
    if [[ "$arch" = rv ]]; then
        test_image_for_qemu="$vfat_fixture_dir/test.img"
        test_script="$script_dir/vfat-mount-integration.sh"
        test_script_verify="$vfat_fixture_dir/vfat-mount-integration.verify.sh"
        basic_script="$vfat_fixture_dir/basic_testcode.sh"
        basic_script_verify="$vfat_fixture_dir/basic_testcode.verify.sh"

        cp --reflink=auto --sparse=auto -- "$test_image" "$test_image_for_qemu"
        debugfs -R "dump /$vfat_test_libc/basic_testcode.sh $basic_script" \
            "$test_image" >/dev/null 2>&1
        printf '\nsh ./vfat-mount-integration.sh\n' >> "$basic_script"
        debugfs -w -R "write $test_script /$vfat_test_libc/vfat-mount-integration.sh" \
            "$test_image_for_qemu" >/dev/null 2>&1
        debugfs -R "dump /$vfat_test_libc/vfat-mount-integration.sh $test_script_verify" \
            "$test_image_for_qemu" >/dev/null 2>&1
        if ! cmp -s "$test_script" "$test_script_verify"; then
            echo "Failed to add the local VFAT check to the temporary test image" >&2
            exit 1
        fi
        debugfs -w -R "rm /$vfat_test_libc/basic_testcode.sh" \
            "$test_image_for_qemu" >/dev/null 2>&1
        debugfs -w -R "write $basic_script /$vfat_test_libc/basic_testcode.sh" \
            "$test_image_for_qemu" >/dev/null 2>&1
        debugfs -R "dump /$vfat_test_libc/basic_testcode.sh $basic_script_verify" \
            "$test_image_for_qemu" >/dev/null 2>&1
        if ! cmp -s "$basic_script" "$basic_script_verify"; then
            echo "Failed to add the local VFAT check to the temporary test image" >&2
            exit 1
        fi
    fi

    truncate -s 32M "$vfat_disk"
    sfdisk "$vfat_disk" <<'EOF'
label: dos
unit: sectors

start=2048,size=2048,type=83
start=4096,size=61440,type=06
EOF
    mkfs.vfat -F 16 --offset=4096 -n STARTEST "$vfat_disk" 30720
    printf '%s\n' 'StarryOS VFAT mount verification' > "$vfat_fixture_dir/mount-marker.txt"
    mcopy -i "$vfat_disk@@2097152" \
        "$vfat_fixture_dir/mount-marker.txt" ::/mount-marker.txt
    echo "Prepared VFAT test disk: $vfat_disk (MBR partition 2)"
fi
if [[ "$test_selector" = unix_abstract_bind ]]; then
    if [[ "${CI_TEST:-n}" = y ]]; then
        echo "unix_abstract_bind cannot capture guest status with CI_TEST=y" >&2
        exit 2
    fi
    if [[ "$snapshot" != y ]]; then
        echo "unix_abstract_bind requires SNAPSHOT=y to protect the root disk" >&2
        exit 2
    fi
    if [[ "${RUN_MODE:-}" != test ]]; then
        echo "unix_abstract_bind is a test-mode regression" >&2
        exit 2
    fi
    if [[ -n "${EXTRA_DISK:-}" ]]; then
        echo "unix_abstract_bind uses its own temporary fixture disk; unset EXTRA_DISK" >&2
        exit 2
    fi

    script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
    repo_dir=$(dirname -- "$script_dir")
    mkdir -p "$repo_dir/target/local-tests"
    unix_fixture_dir=$(mktemp -d "$repo_dir/target/local-tests/unix-abstract-bind.XXXXXX")
    trap cleanup_fixtures EXIT
    trap 'terminate_qemu INT 130' INT
    trap 'terminate_qemu TERM 143' TERM
    trap 'terminate_qemu HUP 129' HUP

    for libc in musl glibc; do
        case "$arch:$libc" in
            rv:musl) compiler=riscv64-linux-musl-gcc ;;
            rv:glibc) compiler=riscv64-linux-gnu-gcc ;;
            la:musl) compiler=loongarch64-linux-musl-gcc ;;
            la:glibc) compiler=loongarch64-linux-gnu-gcc ;;
            *) echo "Unsupported unix_abstract_bind architecture/libc: $arch/$libc" >&2; exit 2 ;;
        esac
        "$compiler" -std=c11 -static -O2 -Wall -Wextra -Werror -pthread \
            "$script_dir/unix_abstract_bind_regression.c" \
            -o "$unix_fixture_dir/unix_abstract_bind_$libc"
    done

    unix_fixture_disk="$unix_fixture_dir/unix_abstract_bind.img"
    truncate -s 31M "$unix_fixture_disk"
    sfdisk "$unix_fixture_disk" <<'EOF'
label: dos
unit: sectors

start=2048,size=61440,type=06
EOF
    mkfs.vfat -F 16 --offset=2048 -n STARTEST "$unix_fixture_disk" 30720
    for libc in musl glibc; do
        mcopy -i "$unix_fixture_disk@@1048576" \
            "$unix_fixture_dir/unix_abstract_bind_$libc" \
            "::/unix_abstract_bind_$libc"
    done
    if [[ "${UNIX_ABSTRACT_BIND_TEST_FORCE_FAILURE:-0}" = 1 ]]; then
        printf '%s\n' 'intentional guest failure' >"$unix_fixture_dir/force_guest_failure"
        mcopy -i "$unix_fixture_disk@@1048576" \
            "$unix_fixture_dir/force_guest_failure" ::/force_guest_failure
    fi
    echo "Prepared temporary abstract socket regression disk: $unix_fixture_disk"
fi


qemu_args=()
case "$arch" in
    rv)
        qemu=qemu-system-riscv64
        qemu_args=(
            -machine virt -kernel "$kernel" -m "$memory" "${console_args[@]}" -smp "$cpus"
            -bios default
        )
        if [[ -n "$vfat_disk" ]]; then
            qemu_args+=(
                -drive "file=$vfat_disk,if=none,format=raw,id=x0"
                -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0
                -drive "file=$test_image_for_qemu,if=none,format=raw,id=x1"
                -device virtio-blk-device,drive=x1,bus=virtio-mmio-bus.1
            )
            extra_disk_bus=virtio-mmio-bus.2
            extra_disk_id=x2
        elif [[ -n "${unix_fixture_dir:-}" ]]; then
            qemu_args+=(
                -drive "file=$unix_fixture_disk,if=none,format=raw,id=x0"
                -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0
                -drive "file=$test_image_for_qemu,if=none,format=raw,id=x1"
                -device virtio-blk-device,drive=x1,bus=virtio-mmio-bus.1
            )
            extra_disk_bus=virtio-mmio-bus.2
            extra_disk_id=x2
        else
            qemu_args+=(
                -drive "file=$test_image_for_qemu,if=none,format=raw,id=x0"
                -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0
            )
            extra_disk_bus=virtio-mmio-bus.1
            extra_disk_id=x1
        fi
        qemu_args+=(
            -no-reboot
            -device virtio-net-device,netdev=net -netdev user,id=net
            -rtc base=utc
        )
        if [[ -n "$unix_fixture_dir" ]]; then
            extra_disk=
        else
            extra_disk=${EXTRA_DISK:-disk.img}
        fi
        if [[ -n "$extra_disk" && -f "$extra_disk" ]]; then
            qemu_args+=(
                -drive "file=$extra_disk,if=none,format=raw,id=$extra_disk_id"
                -device "virtio-blk-device,drive=$extra_disk_id,bus=$extra_disk_bus"
            )
        fi
        ;;
    la)
        qemu=qemu-system-loongarch64
        hostfwd_port=${HOSTFWD_PORT:-5555}
        if [[ ! "$hostfwd_port" =~ ^[0-9]+$ ]] || (( hostfwd_port < 1 || hostfwd_port > 65535 )); then
            echo "HOSTFWD_PORT must be an integer from 1 to 65535, got: $hostfwd_port" >&2
            exit 2
        fi
        qemu_args=(
            -kernel "$kernel" -m "$memory" "${console_args[@]}" -smp "$cpus"
            -no-reboot
            -device virtio-net-pci,netdev=net0
            -netdev "user,id=net0,hostfwd=tcp::${hostfwd_port}-:5555,hostfwd=udp::${hostfwd_port}-:5555"
            -rtc base=utc
        )
        if [[ -n "$vfat_disk" ]]; then
            qemu_args+=(
                -drive "file=$vfat_disk,if=none,format=raw,id=vfat"
                -device virtio-blk-pci,drive=vfat
            )
        fi
        extra_disk=${EXTRA_DISK:-disk-la.img}
        if [[ -n "$unix_fixture_dir" ]]; then
            extra_disk="$unix_fixture_dir/unix_abstract_bind.img"
        fi
        if [[ -f "$extra_disk" ]]; then
            qemu_args+=(
                -drive "file=$extra_disk,if=none,format=raw,id=x1"
                -device virtio-blk-pci,drive=x1
            )
        fi
        # The last probed block device holds the EXT4 root.
        qemu_args+=(
            -drive "file=$test_image,if=none,format=raw,id=x0"
            -device virtio-blk-pci,drive=x0
        )
        ;;
    *)
        echo "Architecture must be rv or la, got: $arch" >&2
        exit 2
        ;;
esac

if ! command -v "$qemu" >/dev/null 2>&1; then
    echo "QEMU executable not found: $qemu" >&2
    exit 1
fi

if [[ "$snapshot" = y ]]; then
    qemu_args+=(-snapshot)
elif [[ "$snapshot" != n ]]; then
    echo "Snapshot setting must be y or n, got: $snapshot" >&2
    exit 2
fi

# Carry an optional runtime selector in DTB bootargs so many isolated VMs can
# reuse the same test kernel.
if [[ -n "${TEST_SHARD:-}" ]]; then
    if [[ ! "$TEST_SHARD" =~ ^[A-Za-z0-9_.,:+-]+$ ]]; then
        echo "Invalid test shard selector: $TEST_SHARD" >&2
        exit 2
    fi
    qemu_args+=(-append "starryos.test=$TEST_SHARD")
fi

# QEMU_ARGS is an optional whitespace-separated list of extra QEMU arguments.
if [[ -n "${QEMU_ARGS:-}" ]]; then
    read -r -a extra_args <<< "$QEMU_ARGS"
    qemu_args+=("${extra_args[@]}")
fi

python3 -B scripts/full_run.py "$arch" "$test_image_for_qemu" "$snapshot" "$qemu" "${qemu_args[@]}"
"$qemu" --version | head -n 1
printf 'Launching:'
printf ' %q' "$qemu" "${qemu_args[@]}"
printf '\n'
if [[ -z "$vfat_fixture_dir" && -z "$unix_fixture_dir" ]]; then
    exec "$qemu" "${qemu_args[@]}"
fi

if [[ -n "$unix_fixture_dir" ]]; then
    guest_status_log="$unix_fixture_dir/qemu.log"
    timeout --signal=TERM --kill-after=5s 30s "$qemu" "${qemu_args[@]}" \
        >"$guest_status_log" 2>&1 &
else
    "$qemu" "${qemu_args[@]}" &
fi
qemu_pid=$!
if wait "$qemu_pid"; then
    qemu_status=0
else
    qemu_status=$?
fi
qemu_pid=
if [[ -n "$guest_status_log" ]]; then
    cat "$guest_status_log"
    if [[ "$qemu_status" -eq 124 || "$qemu_status" -eq 137 ]]; then
        echo "unix_abstract_bind QEMU exceeded its 30s time limit" >&2
        exit 1
    fi
    guest_status=$(sed -n 's/.*UNIX_ABSTRACT_BIND_GUEST_STATUS=\([0-9][0-9]*\).*/\1/p' "$guest_status_log" | tail -n 1)
    if [[ -z "$guest_status" ]]; then
        echo "Missing abstract socket guest status marker" >&2
        exit 1
    fi
    if [[ "$guest_status" != 0 ]]; then
        echo "Guest abstract socket regression exited with status $guest_status" >&2
        exit 1
    fi
fi
exit "$qemu_status"
