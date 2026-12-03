#!/bin/sh
set -eu

if [ "$#" -lt 1 ]; then
    echo "Usage: sh scripts/test.sh <rv|la> [filter ...]" >&2
    echo "Examples: sh scripts/test.sh rv; sh scripts/test.sh rv ltp:open10 ltp:openat01" >&2
    exit 2
fi

arch=$1
shift
exec just test "$arch" "$@"
