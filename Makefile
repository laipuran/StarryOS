# Build Options
export ARCH := riscv64
export LOG := warn
export DWARF := y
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
	APP_FEATURES += starry-api/memtrack
endif

.DEFAULT_GOAL := all

# Competition artifacts: keep each architecture's generated configuration
# separate so building one target does not invalidate the other.
.PHONY: all kernel-rv kernel-la test-rv test-la prepare-vendor
all: kernel-rv kernel-la

prepare-vendor:
	@sh scripts/prepare-vendor.sh

$(AXCONFIG_GEN): Cargo.lock vendor/axconfig-gen-0.2.1/Cargo.lock cargo/config.toml | prepare-vendor
	@cargo --config cargo/config.toml install --force --locked --offline \
		--root "$(CURDIR)/target/build-tools" --version '=0.2.1' axconfig-gen

kernel-rv kernel-la defconfig justrun: $(AXCONFIG_GEN)

kernel-rv:
	@$(MAKE) -C make ARCH=riscv64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(CURDIR)/.axconfig-rv.toml build
	@cp $(CURDIR)/starryos_riscv64-qemu-virt.elf $@

kernel-la:
	@$(MAKE) -C make ARCH=loongarch64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(CURDIR)/.axconfig-la.toml build
	@cp $(CURDIR)/starryos_loongarch64-qemu-virt.elf $@

TEST_IMAGE ?= sdcard-rv.img
TEST_IMAGE_LA ?= sdcard-la.img
TEST_ONLY ?=

test-rv: kernel-rv
	@$(MAKE) -C make ARCH=riscv64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(CURDIR)/.axconfig-rv.toml DISK_IMG=$(TEST_IMAGE) TEST_ONLY=$(TEST_ONLY) BLK=y NET=y MEM=1G justrun

test-la: kernel-la
	@$(MAKE) -C make ARCH=loongarch64 APP=$(CURDIR) APP_NAME=starryos OUT_CONFIG=$(CURDIR)/.axconfig-la.toml DISK_IMG=$(TEST_IMAGE_LA) TEST_ONLY=$(TEST_ONLY) BLK=y NET=y MEM=1G justrun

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

defconfig justrun clean:
	@$(MAKE) -C make $@

build run debug disasm: defconfig
	@$(MAKE) -C make $@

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
