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

test_filter=${TEST_SHARD:-${TEST_ONLY:-}}
test_filter=${test_filter#musl:}
test_filter=${test_filter#glibc:}
vfat_fixture_dir=
vfat_disk=
qemu_pid=

cleanup_vfat_fixture() {
    local status=$?
    trap - EXIT
    trap '' INT TERM HUP
    if [[ -n "$qemu_pid" ]]; then
        kill -TERM "$qemu_pid" 2>/dev/null || true
        wait "$qemu_pid" 2>/dev/null || true
    fi
    rm -rf -- "$vfat_fixture_dir"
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
    mkdir -p /tmp/opencode
    vfat_fixture_dir=$(mktemp -d /tmp/opencode/starryos-vfat.XXXXXX)
    trap cleanup_vfat_fixture EXIT
    trap 'terminate_qemu INT 130' INT
    trap 'terminate_qemu TERM 143' TERM
    trap 'terminate_qemu HUP 129' HUP
    vfat_disk="$vfat_fixture_dir/vda.img"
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
                -drive "file=$test_image,if=none,format=raw,id=x1"
                -device virtio-blk-device,drive=x1,bus=virtio-mmio-bus.1
            )
            extra_disk_bus=virtio-mmio-bus.2
            extra_disk_id=x2
        else
            qemu_args+=(
                -drive "file=$test_image,if=none,format=raw,id=x0"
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
        extra_disk=${EXTRA_DISK:-disk.img}
        if [[ -f "$extra_disk" ]]; then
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
        # The kernel pops the last enumerated block device for the EXT4 root.
        # Put the VFAT fixture first among PCI block devices so it becomes vda.
        if [[ -n "$vfat_disk" ]]; then
            qemu_args+=(
                -drive "file=$vfat_disk,if=none,format=raw,id=vfat"
                -device virtio-blk-pci,drive=vfat
            )
        fi
        extra_disk=${EXTRA_DISK:-disk-la.img}
        if [[ -f "$extra_disk" ]]; then
            qemu_args+=(
                -drive "file=$extra_disk,if=none,format=raw,id=x1"
                -device virtio-blk-pci,drive=x1
            )
        fi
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

"$qemu" --version | head -n 1
printf 'Launching:'
printf ' %q' "$qemu" "${qemu_args[@]}"
printf '\n'
if [[ -z "$vfat_fixture_dir" ]]; then
    exec "$qemu" "${qemu_args[@]}"
fi

"$qemu" "${qemu_args[@]}" &
qemu_pid=$!
if wait "$qemu_pid"; then
    qemu_status=0
else
    qemu_status=$?
fi
qemu_pid=
exit "$qemu_status"
