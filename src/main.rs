#![no_std]
#![no_main]
#![doc = include_str!("../README.md")]

extern crate alloc;

use alloc::{borrow::ToOwned, format, vec::Vec};

pub const CMDLINE: &[&str] = &["/musl/busybox", "sh", "-c", include_str!("init.sh")];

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
    if let Some(test) = option_env!("TEST_ONLY") {
        envs.push(format!("TEST_ONLY={test}"));
    }

    starry_kernel::entry::init(&args, &envs);
}

#[cfg(feature = "vf2")]
extern crate axplat_riscv64_visionfive2;
