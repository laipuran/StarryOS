# Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
# Enter once for the entire goal list, including parallel prerequisites.
ifndef XTEST_MAKE_ENTRY
.DEFAULT_GOAL := all
task_goals := $(or $(MAKECMDGOALS),all)
.PHONY: $(task_goals) xtest-locked
$(task_goals): xtest-locked
xtest-locked:
	@XTEST_MAKE_ENTRY=1 sh scripts/task-lock.sh $(MAKE) --no-print-directory $(task_goals)
else
unexport XTEST_MAKE_ENTRY

# Build Options
export ARCH := riscv64
export LOG := warn
export DWARF := n
export MEMTRACK := n

# QEMU Options
export BLK := y
export NET := y
export VSOCK := n
export MEM := 1G
export ICOUNT := n

# Generated Options
export A := $(CURDIR)
export NO_AXSTD := y
export AX_LIB := axfeat
export APP_FEATURES := qemu
export AXCONFIG_GEN := $(CURDIR)/target/build-tools/bin/axconfig-gen

ifeq ($(MEMTRACK), y)
	APP_FEATURES += starry-kernel/memtrack
endif

.DEFAULT_GOAL := all

# Competition artifacts: keep each architecture's generated configuration
# separate so building one target does not invalidate the other.
.PHONY: all kernel-rv kernel-la run-rv run-la test-rv test-la test-kernel-rv test-kernel-la test-kernel-path-rv test-kernel-path-la contest-run-rv contest-run-la contest-build-rv contest-build-la prepare-vendor
all: export LTP_PROFILE ?= contest
all: kernel-rv kernel-la disk.img disk-la.img

RUNNER_INPUTS := scripts/build-runner.sh runner/Cargo.toml runner/Cargo.lock runner/src/main.rs runner/contest.txt rust-toolchain.toml

disk.img disk-la.img: $(RUNNER_INPUTS) | prepare-vendor
	@sh scripts/build-runner.sh $(if $(filter disk.img,$@),rv,la) $@

prepare-vendor:
	@sh scripts/prepare-vendor.sh

$(AXCONFIG_GEN): Cargo.lock vendor/axconfig-gen-0.2.1/Cargo.lock cargo/config.toml | prepare-vendor
	@cargo --config cargo/config.toml install --force --locked --offline \
		--root "$(CURDIR)/target/build-tools" --version '=0.2.1' axconfig-gen

kernel-rv kernel-la defconfig justrun: $(AXCONFIG_GEN)

kernel-rv:
	@$(MAKE) -C make ARCH=riscv64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(CURDIR)/.axconfig-rv.toml BUS=mmio ELF_ONLY=y RUN_MODE= TEST_ONLY= build
	@cp $(CURDIR)/starryos_riscv64-qemu-virt.elf $@

kernel-la:
	@$(MAKE) -C make ARCH=loongarch64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(CURDIR)/.axconfig-la.toml ELF_ONLY=y RUN_MODE= TEST_ONLY= build
	@cp $(CURDIR)/starryos_loongarch64-qemu-virt.elf $@

TEST_IMAGE ?= testdata/sdcard-rv.img
TEST_IMAGE_LA ?= testdata/sdcard-la.img
TEST_ONLY ?=
# Compile-time mode: `shell` starts interactive BusyBox; `test` runs init's suite.
RUN_MODE ?=
SNAPSHOT ?= y
SMP ?= 1
RUN_KEY = $(shell printf '%s\n' '$(RUN_MODE)|$(TEST_ONLY)|$(MEM)|$(SMP)|$(MODE)|$(FEATURES)|$(APP_FEATURES)|$(MEMTRACK)|$(DWARF)|$(LOG)' | sha256sum | cut -c1-16)
RUN_DIR = $(CURDIR)/target/contest-run/$(RUN_KEY)

run-rv: RUN_MODE = shell
run-la: RUN_MODE = shell
run-rv: TEST_ONLY =
run-la: TEST_ONLY =
test-rv: RUN_MODE = test
test-la: RUN_MODE = test
test-kernel-rv: RUN_MODE = test
test-kernel-la: RUN_MODE = test
test-kernel-path-rv: RUN_MODE = test
test-kernel-path-la: RUN_MODE = test

run-rv: contest-run-rv
run-la: contest-run-la
test-rv: contest-run-rv
test-la: contest-run-la
ifeq ($(strip $(TEST_ONLY)),)
contest-run-rv: export EXTRA_DISK ?= target/runner/rv/disk.img
contest-run-la: export EXTRA_DISK ?= target/runner/la/disk.img
contest-run-rv: target/runner/rv/disk.img
contest-run-la: target/runner/la/disk.img
target/runner/%/disk.img: $(RUNNER_INPUTS) | prepare-vendor
	@sh scripts/build-runner.sh $* $@
endif
test-kernel-rv: contest-build-rv
test-kernel-la: contest-build-la

test-kernel-path-rv:
	@printf '%s\n' "$(RUN_DIR)/rv/app/starryos_riscv64-qemu-virt.elf"

test-kernel-path-la:
	@printf '%s\n' "$(RUN_DIR)/la/app/starryos_loongarch64-qemu-virt.elf"

# Build into isolated per-mode/per-filter directories so local runs and tests
# never replace the evaluator artifacts produced by make all.
contest-run-rv: contest-build-rv
	@MEM="$(MEM)" SMP="$(SMP)" CI_TEST="$(CI_TEST)" QEMU_ARGS="$(QEMU_ARGS)" TEST_ONLY="$(TEST_ONLY)" RUN_MODE="$(RUN_MODE)" bash scripts/run-contest.sh rv "$(RUN_DIR)/rv/app/starryos_riscv64-qemu-virt.elf" "$(TEST_IMAGE)" "$(SNAPSHOT)"

contest-build-rv: $(AXCONFIG_GEN)
	@$(MAKE) -C make ARCH=riscv64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(RUN_DIR)/rv/axconfig.toml OUT_DIR=$(RUN_DIR)/rv/app TARGET_DIR=$(RUN_DIR)/rv/cargo-target MEM=$(MEM) SMP=$(SMP) BUS=mmio ELF_ONLY=y RUN_MODE="$(RUN_MODE)" TEST_ONLY="$(TEST_ONLY)" build

contest-run-la: contest-build-la
	@MEM="$(MEM)" SMP="$(SMP)" CI_TEST="$(CI_TEST)" QEMU_ARGS="$(QEMU_ARGS)" TEST_ONLY="$(TEST_ONLY)" RUN_MODE="$(RUN_MODE)" bash scripts/run-contest.sh la "$(RUN_DIR)/la/app/starryos_loongarch64-qemu-virt.elf" "$(TEST_IMAGE_LA)" "$(SNAPSHOT)"

contest-build-la: $(AXCONFIG_GEN)
	@$(MAKE) -C make ARCH=loongarch64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(RUN_DIR)/la/axconfig.toml OUT_DIR=$(RUN_DIR)/la/app TARGET_DIR=$(RUN_DIR)/la/cargo-target MEM=$(MEM) SMP=$(SMP) ELF_ONLY=y RUN_MODE="$(RUN_MODE)" TEST_ONLY="$(TEST_ONLY)" build

ROOTFS_URL = https://github.com/Starry-OS/rootfs/releases/download/20260214
ROOTFS_IMG = rootfs-$(ARCH).img

rootfs:
	@if [ ! -f $(ROOTFS_IMG) ]; then \
		echo "Image not found, downloading..."; \
		curl -f -L $(ROOTFS_URL)/$(ROOTFS_IMG).xz -O; \
		xz -d $(ROOTFS_IMG).xz; \
	fi
	@cp $(ROOTFS_IMG) make/disk.img

img:
	@echo -e "\033[33mWARN: The 'img' target is deprecated. Please use 'rootfs' instead.\033[0m"
	@$(MAKE) --no-print-directory rootfs

defconfig justrun:
	@$(MAKE) -C make $@

clean:
	@$(MAKE) -C make clean
	@rm -f $(CURDIR)/kernel-rv $(CURDIR)/kernel-la
	@rm -rf $(CURDIR)/target/contest-run

build debug disasm: defconfig
	@$(MAKE) -C make $@

ifeq ($(ARCH), riscv64)
run: run-rv
else ifeq ($(ARCH), loongarch64)
run: run-la
else
run:
	@echo "Competition run supports ARCH=riscv64 or ARCH=loongarch64" >&2
	@exit 2
endif

ci-test:
	./scripts/ci-test.py $(ARCH)

# Aliases
rv:
	$(MAKE) ARCH=riscv64 run

la:
	$(MAKE) ARCH=loongarch64 run

vf2:
	$(MAKE) ARCH=riscv64 APP_FEATURES=vf2 MYPLAT=axplat-riscv64-visionfive2 BUS=mmio build

.PHONY: build run justrun debug disasm clean
endif
