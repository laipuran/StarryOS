// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
// ArceOS and other dependencies: see Cargo.lock and docs_cn/design.md for sources and local changes.
#![no_std]
#![no_main]
#![doc = include_str!("../README.md")]

extern crate alloc;

use alloc::{borrow::ToOwned, format, vec::Vec};

pub const CMDLINE: &[&str] = &["/musl/busybox", "sh", "-c", include_str!("init.sh")];

fn runtime_test_only() -> Option<&'static str> {
    let bootargs = axhal::dtb::get_chosen_bootargs();

    #[cfg(target_arch = "loongarch64")]
    let bootargs = bootargs.or_else(|| {
        // QEMU 10.0.2 places LoongArch -append text at physical address zero;
        // the platform entry stub passes zero rather than an FDT pointer.
        if option_env!("RUN_MODE") != Some("test") {
            return None;
        }
        let cmdline = axhal::mem::phys_to_virt(axhal::mem::PhysAddr::from_usize(0));
        unsafe { core::ffi::CStr::from_ptr(cmdline.as_mut_ptr().cast()) }
            .to_str()
            .ok()
    });

    bootargs.and_then(|args| {
        args.split_ascii_whitespace()
            .find_map(|arg| arg.strip_prefix("starryos.test="))
    })
}

#[unsafe(no_mangle)]
fn main() {
    let args = CMDLINE
        .iter()
        .copied()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut envs = Vec::new();
    if let Some(mode) = option_env!("RUN_MODE") {
        envs.push(format!("RUN_MODE={mode}"));
    }
    let test =
        runtime_test_only().or_else(|| option_env!("TEST_ONLY").filter(|test| !test.is_empty()));
    if let Some(test) = test {
        envs.push(format!("TEST_ONLY={test}"));
    } else if option_env!("LTP_PROFILE") == Some("contest") {
        envs.push("LTP_PROFILE=contest".to_owned());
    }

    starry_kernel::entry::init(&args, &envs);
}

#[cfg(feature = "vf2")]
extern crate axplat_riscv64_visionfive2;
