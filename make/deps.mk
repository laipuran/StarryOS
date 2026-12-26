# Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
# The repository root Makefile builds the configuration generator offline.
AXCONFIG_GEN ?= $(abspath $(CURDIR)/../target/build-tools/bin/axconfig-gen)
VENDOR_DIR := $(abspath $(CURDIR)/../vendor)
CARGO_CONFIG := $(abspath $(CURDIR)/../cargo/config.toml)

ifeq ($(wildcard $(AXCONFIG_GEN)),)
  $(error Missing axconfig-gen; build from the repository root)
endif
