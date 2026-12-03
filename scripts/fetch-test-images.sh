#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
release=https://github.com/oscomp/testsuits-for-oskernel/releases/download/pre-20250615

case "${1:-all}" in
    rv) arches=rv ;;
    la) arches=la ;;
    all) arches='rv la' ;;
    *) echo "Usage: sh $0 [rv|la|all]" >&2; exit 2 ;;
esac

mkdir -p testdata
scratch=$(mktemp -d testdata/.download.XXXXXX)
trap 'rm -rf -- "$scratch"' EXIT
trap 'exit 1' HUP INT TERM

for arch in $arches; do
    case "$arch" in
        rv) hash=2b59aee4d26681b2d78a8faa615ac216f723a8ea157544e7867bbc8c77aac087 ;;
        la) hash=3cbeae1095d788cd8255e4929bcc6dace96dbe4999b6eaec003ae6fe2cdba42b ;;
    esac

    image="sdcard-$arch.img"
    if [ -e "testdata/$image" ] || [ -L "testdata/$image" ]; then
        echo "Keeping existing testdata/$image"
        continue
    fi

    archive="$scratch/$image.xz"
    curl -fL --retry 3 "$release/$image.xz" -o "$archive"
    printf '%s  %s\n' "$hash" "$archive" | sha256sum -c -
    xz -dc "$archive" > "$scratch/$image"
    if ln "$scratch/$image" "testdata/$image"; then
        echo "Ready: testdata/$image"
    elif [ -e "testdata/$image" ]; then
        echo "Keeping testdata/$image from a concurrent download"
    else
        exit 1
    fi
done
