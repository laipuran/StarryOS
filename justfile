# Daily development commands; the root Makefile remains the competition entry.
set positional-arguments

contest_image := `sed -n 's/^ARG CONTEST_IMAGE=//p' .devcontainer/Dockerfile`
dev_image := "starryos-dev:20260510"
dev_uid := if os() == "linux" { `id -u` } else { "1000" }
dev_gid := if os() == "linux" { `id -g` } else { "1000" }
toolchain := `sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml`
memory := env_var_or_default("MEM", "1G")
cpus := env_var_or_default("SMP", "1")
qemu_args := env_var_or_default("QEMU_ARGS", "")
snapshot := env_var_or_default("SNAPSHOT", "y")
test_timeout := env_var_or_default("TEST_TIMEOUT", "1800")
test_ltp_timeout := env_var_or_default("TEST_LTP_TIMEOUT", "300")
test_min_mem_gib := env_var_or_default("TEST_MIN_MEM_GIB", "2")
test_batch_size := env_var_or_default("TEST_BATCH_SIZE", "32")
test_cpu_affinity := env_var_or_default("TEST_CPU_AFFINITY", "")

default:
    @just --list

# Explicit online setup; normal builds stay offline and never install tools.
setup:
    rustup toolchain install "{{toolchain}}" --no-self-update --profile minimal \
        --component rustfmt,clippy,llvm-tools-preview,rust-src \
        --target riscv64gc-unknown-none-elf,loongarch64-unknown-none-softfloat

# Read-only check; intended to run inside the development container.
doctor:
    #!/usr/bin/env bash
    set -euo pipefail
    export RUSTUP_AUTO_INSTALL=0
    just --version
    make --version
    rustup run "{{toolchain}}" rustc --version
    rustup run "{{toolchain}}" cargo --version
    rustup target list --installed --toolchain "{{toolchain}}" | grep -Fx riscv64gc-unknown-none-elf
    rustup target list --installed --toolchain "{{toolchain}}" | grep -Fx loongarch64-unknown-none-softfloat
    rustup run "{{toolchain}}" cargo fmt --version
    rustup run "{{toolchain}}" cargo clippy --version
    command -v riscv64-linux-musl-cc
    command -v loongarch64-linux-musl-cc
    qemu-system-riscv64 --version
    qemu-system-loongarch64 --version
    command -v mkimage
    command -v sudo
    rust-objcopy --version
    gdb-multiarch --version

build arch="all" mode="release":
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{arch}}" in
        all) target=all ;;
        rv) target=kernel-rv ;;
        la) target=kernel-la ;;
        *) echo "Architecture must be all, rv, or la" >&2; exit 2 ;;
    esac
    case "{{mode}}" in
        release|debug) ;;
        *) echo "Mode must be release or debug" >&2; exit 2 ;;
    esac
    make "$target" MODE="{{mode}}"

clean:
    make clean

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    bash scripts/check.sh --lint-only

check:
    just fmt-check
    just lint

# Online sync without arguments; offline: check or refresh <crate>...
vendor *args:
    @sh scripts/vendor.sh "$@"

images arch="all":
    sh scripts/fetch-test-images.sh "{{arch}}"

# Start the selected kernel image in an interactive BusyBox shell.
run arch:
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{arch}}" in
        rv) target=run-rv ;;
        la) target=run-la ;;
        *) echo "Architecture must be rv or la" >&2; exit 2 ;;
    esac
    make "MEM={{memory}}" "SMP={{cpus}}" "QEMU_ARGS={{qemu_args}}" \
        "RUN_MODE=shell" "TEST_ONLY=" "SNAPSHOT={{snapshot}}" "$target"

# Rebuild and run the UDP receive syscall regression in a private LTP image copy.
udp-recv-contract arch libc:
    @bash scripts/run-udp-recv-contract.sh "{{arch}}" "{{libc}}"


# Run the complete suite, or serially rebuild and run each selected filter.
# Each selected filter is bounded by TEST_TIMEOUT seconds (default 1800).
# Filter examples: ltp:open10, ltp:musl:open10, basic_testcode.sh.
test arch *filters:
    #!/usr/bin/env bash
    set -euo pipefail
    arch="$1"
    shift
    case "$arch" in
        rv) target=test-rv ;;
        la) target=test-la ;;
        *) echo "Architecture must be rv or la" >&2; exit 2 ;;
    esac
    for filter in "$@"; do
        if [[ ! "$filter" =~ ^[A-Za-z0-9_.:-]+$ ]]; then
            echo "Invalid test filter: $filter" >&2
            exit 2
        fi
    done
    run_test() {
        local filter=$1
        local -a command=(
            make "MEM={{memory}}" "SMP={{cpus}}" "QEMU_ARGS={{qemu_args}}"
            "RUN_MODE=test" "TEST_ONLY=$filter" "SNAPSHOT={{snapshot}}" "$target"
        )
        if [[ -n "$filter" ]]; then
            timeout --signal=TERM --kill-after=10s "{{test_timeout}}s" \
                "${command[@]}"
        else
            "${command[@]}"
        fi
    }
    if [[ "$#" -eq 0 ]]; then
        run_test ""
        exit
    fi
    status=0
    for filter in "$@"; do
        echo "===== Running $arch test filter: $filter ====="
        if run_test "$filter"; then
            :
        else
            result=$?
            if [[ "$status" -eq 0 ]]; then status=$result; fi
        fi
    done
    exit "$status"

# Host command: capture and verify one unfiltered run in the pinned container.
test-full arch:
    #!/usr/bin/env bash
    set -euo pipefail
    case "$1" in rv|la) ;; *) echo 'Expected rv or la' >&2; exit 2 ;; esac
    mkdir -p /tmp/opencode
    out=$(mktemp -d "/tmp/opencode/full-$1-XXXXXXXX")
    echo "Evidence: $out"
    revision=$(git rev-parse HEAD)
    git diff --binary "$revision" -- . > "$out/combined.patch"
    CONTAINER_TEST_RESULTS_DIR="$out" just container env \
        RUSTUP_AUTO_INSTALL=0 RUSTUP_TOOLCHAIN="{{toolchain}}" \
        "MEM={{memory}}" "SMP={{cpus}}" SNAPSHOT=y "HOSTFWD_PORT=${HOSTFWD_PORT:-5555}" \
        "FULL_TIMEOUT=${FULL_TIMEOUT:-86400}" \
        python3 -B scripts/test-shards.py --full "$1" "$revision" "{{dev_image}}"

# Build each selected architecture once, then run isolated test shards in
# parallel QEMU instances that reuse that kernel.
test-shards arch="all" jobs="8" *selectors:
    #!/usr/bin/env bash
    set -euo pipefail
    arch="$1"
    jobs="$2"
    shift 2
    results_dir="${TEST_RESULTS_DIR:-/tmp/opencode/starryos-shards}"
    mkdir -p "$results_dir"
    results_dir="$(cd "$results_dir" && pwd)"
    resume_args=()
    if [[ -n "${TEST_RESUME_FROM:-}" ]]; then
        if [[ ! -f "$TEST_RESUME_FROM" ]]; then
            echo "Resume results file not found: $TEST_RESUME_FROM" >&2
            exit 2
        fi
        resume_dir="$(cd "$(dirname "$TEST_RESUME_FROM")" && pwd)"
        resume_file="$resume_dir/$(basename "$TEST_RESUME_FROM")"
        case "$resume_file" in
            "$results_dir"/*)
                resume_relative="${resume_file#"$results_dir"/}"
                resume_args=(--resume-from "/test-results/$resume_relative")
                ;;
            *)
                echo "Resume results must be under $results_dir" >&2
                exit 2
                ;;
        esac
    fi
    CONTAINER_TEST_RESULTS_DIR="$results_dir" just container \
        env "MEM={{memory}}" "SMP={{cpus}}" \
        "SNAPSHOT={{snapshot}}" \
        "TEST_TIMEOUT={{test_timeout}}" "TEST_MIN_MEM_GIB={{test_min_mem_gib}}" \
        "TEST_LTP_TIMEOUT={{test_ltp_timeout}}" \
        "TEST_BATCH_SIZE={{test_batch_size}}" \
        "TEST_CPU_AFFINITY={{test_cpu_affinity}}" \
        TEST_RESULTS_DIR=/test-results \
        python3 scripts/test-shards.py "$arch" "$jobs" "$@" "${resume_args[@]}"

# Existing shell-prompt smoke check, distinct from the competition test suite.
ci-test arch="rv":
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{arch}}" in
        rv)
            if [[ ! -f testdata/sdcard-rv.img ]]; then
                echo "Missing testdata/sdcard-rv.img; prepare it with: just images rv" >&2
                exit 1
            fi
            make ARCH=riscv64 ci-test
            ;;
        la)
            if [[ ! -f testdata/sdcard-la.img ]]; then
                echo "Missing testdata/sdcard-la.img; prepare it with: just images la" >&2
                exit 1
            fi
            make ARCH=loongarch64 ci-test
            ;;
        *) echo "Architecture must be rv or la" >&2; exit 2 ;;
    esac

# Debug path is intentionally separate: it uses the upstream Make/QEMU GDB flow.
debug arch="rv":
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{arch}}" in
        rv) make ARCH=riscv64 MODE=debug GDB=gdb-multiarch debug QEMU_ARGS="{{qemu_args}}" ;;
        la) make ARCH=loongarch64 MODE=debug GDB=gdb-multiarch debug QEMU_ARGS="{{qemu_args}}" ;;
        *) echo "Architecture must be rv or la" >&2; exit 2 ;;
    esac

image-pull:
    docker pull --platform linux/amd64 "{{contest_image}}"

image-build:
    docker build --network=host --platform linux/amd64 \
        --build-arg "DEV_UID={{dev_uid}}" --build-arg "DEV_GID={{dev_gid}}" \
        --tag "{{dev_image}}" --file .devcontainer/Dockerfile .

# Host command: uses the already-built image and never pulls implicitly.
container *command:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ "$#" -eq 0 ]]; then set -- bash; fi
    container_name="starryos-dev-$$-$RANDOM"
    interrupted=0
    docker_pid=
    stop_container() {
        docker stop --timeout 5 "$container_name" >/dev/null 2>&1 \
            || docker rm --force "$container_name" >/dev/null 2>&1 \
            || true
    }
    cleanup() {
        local status=$?
        trap - EXIT
        trap '' INT TERM HUP
        if [[ "$interrupted" -eq 1 ]]; then
            stop_container
            if [[ -n "$docker_pid" ]]; then
                kill -TERM "$docker_pid" 2>/dev/null || true
            fi
            sleep 1
            if [[ -n "$docker_pid" ]]; then
                kill -KILL "$docker_pid" 2>/dev/null || true
            fi
            # The container may be created while the Docker client is exiting.
            stop_container
        fi
        exit "$status"
    }
    trap cleanup EXIT
    trap 'interrupted=1; exit 143' TERM
    trap 'interrupted=1; exit 130' INT
    trap 'interrupted=1; exit 129' HUP
    set -- "{{dev_image}}" "$@"
    if [[ -t 0 && -t 1 ]]; then set -- -it "$@"; fi
    mounts=()
    if [[ -n "${CONTAINER_TEST_RESULTS_DIR:-}" ]]; then
        mounts+=(--mount "type=bind,source=${CONTAINER_TEST_RESULTS_DIR},target=/test-results")
    fi
    # Keep the shell alive to stop the container when this recipe is interrupted.
    docker run --name "$container_name" --rm --pull=never --platform linux/amd64 \
        --network=host "${mounts[@]}" \
        --env PWD=/workspace/starryos \
        --mount "type=bind,source={{justfile_directory()}},target=/workspace/starryos" \
        --workdir /workspace/starryos "$@" <&0 &
    docker_pid=$!
    set +e
    wait "$docker_pid"
    status=$?
    docker_pid=
    set -e
    exit "$status"

# Host command: build in the pinned image, offline, without touching workspace outputs.
judge-build:
    bash scripts/judge-build.sh "{{contest_image}}"
