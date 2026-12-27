// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
//! User address space management and user-space memory access.

mod access;
mod aspace;
mod io;
mod loader;
pub(crate) mod zc;

pub use self::{access::*, aspace::*, io::*, loader::*};
