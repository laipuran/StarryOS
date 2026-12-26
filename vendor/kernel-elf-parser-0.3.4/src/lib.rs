// Modified by Team 又是内核 (2026) from kernel-elf-parser 0.3.4 (crates.io).
#![cfg_attr(not(test), no_std)]
#![doc = include_str!("../README.md")]

extern crate alloc;

mod auxv;
mod info;
mod user_stack;

pub use self::{
    auxv::*,
    info::*,
    user_stack::{app_stack_region, app_stack_region_with_execfn},
};
