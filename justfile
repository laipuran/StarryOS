# Human-facing commands. Automation calls the same scripts or Make targets directly.
set positional-arguments

contest_image := `sed -n 's/^ARG CONTEST_IMAGE=//p' .devcontainer/Dockerfile`
dev_image := `bash scripts/container.sh --print-image`
dev_uid := if os() == "linux" { `id -u` } else { "1000" }
dev_gid := if os() == "linux" { `id -g` } else { "1000" }
toolchain := `sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml`

[private]
default:
    @just --list

# Explicit online setup; normal builds stay offline.
setup:
    rustup toolchain install "{{toolchain}}" --no-self-update --profile minimal \
        --component rustfmt,clippy,llvm-tools-preview,rust-src \
        --target riscv64gc-unknown-none-elf,loongarch64-unknown-none-softfloat

# Read-only check inside the development container.
doctor:
    @bash scripts/doctor.sh

build arch="all" mode="release":
    #!/usr/bin/env bash
    set -euo pipefail
    case "$1" in
        all) target=all ;;
        rv|la) target="kernel-$1" ;;
        *) echo "Architecture must be all, rv, or la" >&2; exit 2 ;;
    esac
    case "$2" in release|debug) ;; *) echo "Mode must be release or debug" >&2; exit 2 ;; esac
    make "$target" MODE="$2"

clean:
    make clean

fmt:
    cargo fmt --all
    cargo fmt --manifest-path runner/Cargo.toml

# Formatting, vendor integrity, Python tests, Clippy and both runners.
check:
    bash scripts/check.sh

# Host: test and lint the standalone xtest workspace offline.
check-xtest:
    cargo +stable test --manifest-path tools/xtest/Cargo.toml --locked --offline
    cargo +stable clippy --manifest-path tools/xtest/Cargo.toml --locked --offline --all-targets -- -D warnings

[private]
fmt-check:
    bash scripts/check.sh --fmt-only

[private]
lint:
    bash scripts/check.sh --lint-only

# Online sync without arguments; offline: check or refresh <crate>...
vendor *args:
    @sh scripts/vendor.sh "$@"

images arch="all":
    sh scripts/fetch-test-images.sh "$1"

# Start the competition ELF in an interactive BusyBox shell.
run arch:
    @case "$1" in rv|la) make "MEM=${MEM:-1G}" "SMP=${SMP:-1}" "QEMU_ARGS=${QEMU_ARGS:-}" "SNAPSHOT=${SNAPSHOT:-y}" RUN_MODE=shell TEST_ONLY= "run-$1" ;; *) echo 'Expected rv or la' >&2; exit 2 ;; esac

# Examples: ltp:open10, ltp:musl:open10, basic_testcode.sh.
test arch *filters:
    @sh scripts/test.sh "$@"

# Host: direct access to the Rust xtest CLI (builds only when changed).
xtest *args:
    @cargo +stable run --quiet --manifest-path tools/xtest/Cargo.toml --locked --offline -- "$@"

# Host: run the unfiltered workflow through xtest.
test-full arch *args:
    @cargo +stable run --quiet --manifest-path tools/xtest/Cargo.toml --locked --offline -- full "$@"

# Host: run isolated shards in parallel through xtest scan/resume.
test-shards arch="all" jobs="8" *selectors:
    #!/usr/bin/env bash
    set -euo pipefail
    arch=${1:?}
    jobs=${2:?}
    shift 2
    results=${TEST_RESULTS_DIR:-/tmp/opencode/starryos-shards}
    mkdir -p "$results"
    results=$(realpath "$results")
    run=(cargo +stable run --quiet --manifest-path tools/xtest/Cargo.toml --locked --offline --)
    if [[ -n ${TEST_RESUME_FROM:-} ]]; then
        if [[ $# -ne 0 ]]; then
            echo "--resume-from cannot be combined with selectors" >&2
            exit 2
        fi
        if [[ ! -f ${TEST_RESUME_FROM:-} ]]; then
            echo "Expected an existing results file under $results" >&2
            exit 2
        fi
        resume=$(realpath "$TEST_RESUME_FROM")
        if [[ $resume != "$results/"* ]]; then
            echo "Expected an existing results file under $results" >&2
            exit 2
        fi
        exec "${run[@]}" resume "$resume" --arch "$arch" -j "$jobs" --results-dir "$results"
    fi
    if [[ $# -eq 0 ]]; then
        exec "${run[@]}" scan "$arch" -j "$jobs" --results-dir "$results"
    fi
    exec "${run[@]}" scan "$arch" -j "$jobs" --results-dir "$results" -- "$@"

[private]
udp-recv-contract arch libc:
    @bash scripts/run-udp-recv-contract.sh "$@"

[private]
ci-test arch="rv":
    @case "$1" in rv) arch=riscv64 ;; la) arch=loongarch64 ;; *) echo 'Expected rv or la' >&2; exit 2 ;; esac; \
        test -f "testdata/sdcard-$1.img" || { echo "Prepare the disk with: just images $1" >&2; exit 1; }; \
        make ARCH="$arch" ci-test

debug arch="rv":
    @case "$1" in rv) arch=riscv64 ;; la) arch=loongarch64 ;; *) echo 'Expected rv or la' >&2; exit 2 ;; esac; \
        make ARCH="$arch" MODE=debug GDB=gdb-multiarch debug QEMU_ARGS="${QEMU_ARGS:-}"

image-pull:
    docker pull --platform linux/amd64 "{{contest_image}}"

image-build:
    docker build --network=host --platform linux/amd64 \
        --build-arg "DEV_UID={{dev_uid}}" --build-arg "DEV_GID={{dev_gid}}" \
        --tag "{{dev_image}}" --file .devcontainer/Dockerfile .

# Host: use the prebuilt image without pulling.
container *command:
    @bash scripts/container.sh "$@"

# Host: offline build in the pinned competition image.
judge-build:
    bash scripts/judge-build.sh "{{contest_image}}"
