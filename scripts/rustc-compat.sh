#!/bin/sh
set -eu

compiler=$1
shift
case "${1-} ${2-}" in
    '--crate-name axio')
        set -- "$@" '-Zcrate-attr=feature(unsigned_signed_diff)'
        ;;
    '--crate-name starry_vm'|'--crate-name axnet_ng'|'--crate-name starry_kernel')
        set -- "$@" '-Zcrate-attr=feature(maybe_uninit_slice)'
        ;;
esac
exec "$compiler" "$@"
