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

qemu_args=()
case "$arch" in
    rv)
        qemu=qemu-system-riscv64
        qemu_args=(
            -machine virt -kernel "$kernel" -m "$memory" "${console_args[@]}" -smp "$cpus"
            -bios default
            -drive "file=$test_image,if=none,format=raw,id=x0"
            -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0
            -no-reboot
            -device virtio-net-device,netdev=net -netdev user,id=net
            -rtc base=utc
        )
        extra_disk=${EXTRA_DISK:-disk.img}
        if [[ -f "$extra_disk" ]]; then
            qemu_args+=(
                -drive "file=$extra_disk,if=none,format=raw,id=x1"
                -device virtio-blk-device,drive=x1,bus=virtio-mmio-bus.1
            )
        fi
        ;;
    la)
        qemu=qemu-system-loongarch64
        qemu_args=(
            -kernel "$kernel" -m "$memory" "${console_args[@]}" -smp "$cpus"
            -drive "file=$test_image,if=none,format=raw,id=x0"
            # The published command names a virtio-mmio bus here, but this is a
            # PCI device and QEMU has no virtio-mmio-bus.0 on this machine.
            -device virtio-blk-pci,drive=x0
            -no-reboot
            -device virtio-net-pci,netdev=net0
            -netdev user,id=net0,hostfwd=tcp::5555-:5555,hostfwd=udp::5555-:5555
            -rtc base=utc
        )
        extra_disk=${EXTRA_DISK:-disk-la.img}
        if [[ -f "$extra_disk" ]]; then
            qemu_args+=(
                -drive "file=$extra_disk,if=none,format=raw,id=x1"
                -device virtio-blk-pci,drive=x1
            )
        fi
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

# QEMU_ARGS is an optional whitespace-separated list of extra QEMU arguments.
if [[ -n "${QEMU_ARGS:-}" ]]; then
    read -r -a extra_args <<< "$QEMU_ARGS"
    qemu_args+=("${extra_args[@]}")
fi

"$qemu" --version | head -n 1
printf 'Launching:'
printf ' %q' "$qemu" "${qemu_args[@]}"
printf '\n'
exec "$qemu" "${qemu_args[@]}"
