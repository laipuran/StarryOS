//! The core functionality of a monolithic kernel, including loading user
//! programs and managing processes.

#![no_std]
#![feature(likely_unlikely)]
#![feature(bstr)]
#![allow(missing_docs)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

extern crate alloc;
extern crate axruntime;

#[macro_use]
extern crate axlog;

pub mod entry;
#[cfg(target_arch = "loongarch64")]
pub mod la_sched_compat;

mod config;
mod file;
mod memops;
mod mm;
mod pseudofs;
mod syscall;
mod taint;
mod task;
mod time;
