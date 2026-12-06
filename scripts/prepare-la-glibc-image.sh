#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

if [[ $# != 2 ]]; then
    echo "Usage: bash $0 <public-la.img> <new-local-la.img>" >&2
    exit 2
fi
input=$1
output=$2
if [[ ! -f "$input" || -e "$output" || -L "$output" ]]; then
    echo "Need an existing LA input and a new output path: $input -> $output" >&2
    exit 2
fi

# The glibc loader and locale lookup both use /usr/lib64 via the test init's
# link to /glibc/lib. Keep the release image unchanged for baseline runs.
locale=/usr/lib/locale/C.utf8
unwinder=$(loongarch64-linux-gnu-gcc -print-file-name=libgcc_s.so.1)
if [[ ! -r "$locale/LC_CTYPE" || ! -r "$unwinder" ]]; then
    echo "Run in the project Dev Container with C.UTF-8 and LoongArch GCC installed" >&2
    exit 1
fi
if ! debugfs -R 'stat /glibc/lib/ld-linux-loongarch-lp64d.so.1' "$input" 2>/dev/null | grep -q '^Inode:'; then
    echo "Missing the LoongArch glibc loader in $input" >&2
    exit 1
fi

scratch=$(mktemp -d "$(dirname -- "$output")/.la-glibc.XXXXXX")
resources=
cleanup() {
    rm -rf -- "$scratch"
    if [[ -n "$resources" ]]; then
        rm -rf -- "$resources"
    fi
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
resources=$(mktemp -d /tmp/starry-la-glibc.XXXXXX)
ln -s -- "$(realpath -- "$unwinder")" "$resources/libgcc_s.so.1"
ln -s -- "$locale" "$resources/C.utf8"
image=$scratch/test.img
cp --reflink=auto --sparse=always -- "$input" "$image"

stat_image() {
    debugfs -R "stat $1" "$image" 2>/dev/null
}

ensure_dir() {
    if ! stat_image "$1" | grep -q '^Inode:'; then
        debugfs -w -R "mkdir $1" "$image" >/dev/null 2>&1
    fi
    if ! stat_image "$1" | grep -q 'Type: directory'; then
        echo "Cannot create directory in the test image: $1" >&2
        exit 1
    fi
}

install_missing() {
    local file=$1 guest_path=$2
    if stat_image "$guest_path" | grep -q '^Inode:'; then
        return
    fi
    debugfs -w -R "write $file $guest_path" "$image" >/dev/null 2>&1
    debugfs -R "dump $guest_path $resources/verify" "$image" >/dev/null 2>&1
    if ! cmp -s -- "$file" "$resources/verify"; then
        echo "Could not install $guest_path in the test image" >&2
        exit 1
    fi
    rm -- "$resources/verify"
}

libdir=/glibc/lib
install_missing "$resources/libgcc_s.so.1" "$libdir/libgcc_s.so.1"
ensure_dir "$libdir/locale"
ensure_dir "$libdir/locale/C.utf8"
find -L "$resources/C.utf8" -mindepth 1 -printf '%P\0' >"$resources/locale-files"
while IFS= read -r -d '' path; do
    if [[ -d "$resources/C.utf8/$path" ]]; then
        ensure_dir "$libdir/locale/C.utf8/$path"
    else
        install_missing "$resources/C.utf8/$path" "$libdir/locale/C.utf8/$path"
    fi
done <"$resources/locale-files"

# Publish without overwriting a path that appeared while preparing the image.
ln -- "$image" "$output"
printf 'Prepared private LA glibc test image: %s\n' "$output"
