#!/bin/sh
set -eu

# https://musl.libc.org/releases/musl-1.2.5.tar.gz (MIT; see COPYRIGHT)
# third_party/musl-sched.patch enables the four Linux scheduler syscalls.
# Buildroot package/musl/0002-package-musl-Make-scheduler-functions-Linux-compatib.patch
cd "$(dirname "$0")/../third_party"
sha256sum -c - <<'EOF'
a9a118bbe84d8764da0ea0d28b3ab3fae8477fc7e4085d90102b8596fc7c75e4  musl-1.2.5.tar.gz
d074724a3edc8f9a86b207ce4baf9a9b24a5f24cb26d1075f3df6bdb8e9495a7  musl-sched.patch
EOF
work=$(mktemp -d "$OUT_DIR/musl.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
tar -xzf musl-1.2.5.tar.gz --strip-components=1 -C "$work"
patch -s -F0 -d "$work" -p1 < musl-sched.patch
cd "$work"
unset ARCH CROSS_COMPILE MAKEFLAGS MFLAGS CC CFLAGS CPPFLAGS LDFLAGS AR RANLIB
CC=loongarch64-linux-musl-gcc CFLAGS=-mabi=lp64d LDFLAGS=-mabi=lp64d \
    ./configure --target=loongarch64-linux-musl --disable-static --disable-wrapper
make -j2 lib/libc.so
# Preserve the release's notices with the interpreter embedded in the kernel.
loongarch64-linux-musl-objcopy --strip-unneeded --add-section .musl.copyright=COPYRIGHT \
    lib/libc.so "$OUT_DIR/ld-musl-loongarch-lp64d.so.1"
