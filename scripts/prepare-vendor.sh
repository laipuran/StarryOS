#!/bin/sh
set -eu

for checksum in vendor/*/cargo-checksum.json; do
    if [ ! -f "$checksum" ]; then
        echo 'Missing vendored dependency checksums; run sh scripts/vendor.sh.' >&2
        exit 1
    fi
    link="${checksum%/*}/.cargo-checksum.json"
    if [ -L "$link" ] && [ "$(readlink "$link")" = cargo-checksum.json ]; then
        continue
    fi
    ln -s cargo-checksum.json "$link" || {
        [ -L "$link" ] && [ "$(readlink "$link")" = cargo-checksum.json ]
    }
done
