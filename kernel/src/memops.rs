#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(include_str!("memops_rv.S"));

#[cfg(target_arch = "loongarch64")]
core::arch::global_asm!(include_str!("memops_la.S"));

unsafe extern "C" {
    /// Returns 1 when every byte in the buffer is zero.
    pub fn mem_is_zero(buf: *const u8, len: usize) -> usize;
}
