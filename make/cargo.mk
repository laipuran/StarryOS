# Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
# Cargo features and build args

ifeq ($(V),1)
  verbose := -v
else ifeq ($(V),2)
  verbose := -vv
else
  verbose :=
endif

build_args-release := --release

build_args := \
  --locked \
  --offline \
  -Z unstable-options \
  --target $(TARGET) \
  --target-dir $(TARGET_DIR) \
  $(build_args-$(MODE)) \
  $(verbose)

RUSTFLAGS_LINK_ARGS := -C link-arg=-T$(LD_SCRIPT) -C link-arg=-no-pie -C link-arg=-znostart-stop-gc
ifneq ($(filter $(ARCH),riscv64 loongarch64),)
RUSTFLAGS_LINK_ARGS += -C link-arg=--wrap=memcpy -C link-arg=--wrap=memset
endif
RUSTDOCFLAGS := -Z unstable-options --enable-index-page -D rustdoc::broken_intra_doc_links

ifeq ($(MAKECMDGOALS), doc_check_missing)
  RUSTDOCFLAGS += -D missing-docs
endif

# These library APIs were still gated in the contest image's compiler.
rustc_compat = $(if $(findstring 60dabef95,$(shell rustc --version)),\
  RUSTC_WRAPPER="$(abspath $(CURDIR)/../scripts/rustc-compat.sh)")

define cargo_build
  $(call run_cmd,$(rustc_compat) RUN_MODE="$(RUN_MODE)" TEST_ONLY="$(TEST_ONLY)" cargo -C $(1) --config "$(CARGO_CONFIG)" build,$(build_args) --features "$(strip $(2))")
endef
