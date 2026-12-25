#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(include_str!("memops_rv.S"));

#[cfg(target_arch = "loongarch64")]
core::arch::global_asm!(include_str!("memops_la.S"));
