// Linker-wrapped kernel memcpy/memset for RV64. These keep a0 as the return
// value and only touch caller-saved registers. No stack or vector state is
// used. Overlapping ranges are undefined as for the standard memcpy/memset.

.p2align 2
.section .text.__wrap_memset,"ax"
.global __wrap_memset
.type __wrap_memset, @function
__wrap_memset:
    mv t0, a0
    beqz a2, .Lms_done
    andi t1, a1, 0xff
    li t3, 8
    bltu a2, t3, .Lms_tail
    slli t2, t1, 8
    or t1, t1, t2
    slli t2, t1, 16
    or t1, t1, t2
    slli t2, t1, 32
    or t1, t1, t2
.Lms_align:
    andi t3, t0, 7
    beqz t3, .Lms_blocks
    sb t1, 0(t0)
    addi t0, t0, 1
    addi a2, a2, -1
    j .Lms_align
.Lms_blocks:
    li t3, 128
    bltu a2, t3, .Lms_words
.Lms_block:
    .irp off, 0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120
    sd t1, \off(t0)
    .endr
    addi t0, t0, 128
    addi a2, a2, -128
    bgeu a2, t3, .Lms_block
.Lms_words:
    li t3, 8
    bltu a2, t3, .Lms_tail
.Lms_word:
    sd t1, 0(t0)
    addi t0, t0, 8
    addi a2, a2, -8
    bgeu a2, t3, .Lms_word
.Lms_tail:
    beqz a2, .Lms_done
.Lms_tail_loop:
    sb t1, 0(t0)
    addi t0, t0, 1
    addi a2, a2, -1
    bnez a2, .Lms_tail_loop
.Lms_done:
    ret
.size __wrap_memset, .-__wrap_memset

.p2align 2
.section .text.__wrap_memcpy,"ax"
.global __wrap_memcpy
.type __wrap_memcpy, @function
__wrap_memcpy:
    mv t0, a0
    beqz a2, .Lmc_done
    li t3, 16
    bltu a2, t3, .Lmc_tail
    xor t3, a0, a1
    andi t3, t3, 7
    bnez t3, .Lmc_misaligned
    andi t3, t0, 7
    beqz t3, .Lmc_aligned
.Lmc_peel:
    lbu t2, 0(a1)
    sb t2, 0(t0)
    addi a1, a1, 1
    addi t0, t0, 1
    addi a2, a2, -1
    andi t3, t0, 7
    bnez t3, .Lmc_peel
    beqz a2, .Lmc_done
.Lmc_aligned:
    li t3, 512
    bltu a2, t3, .Lmc_words
.Lmc_block:
    ld t4, 0(a1)
    sd t4, 0(t0)
    ld t5, 8(a1)
    sd t5, 8(t0)
    ld t6, 16(a1)
    sd t6, 16(t0)
    ld a3, 24(a1)
    sd a3, 24(t0)
    ld a4, 32(a1)
    sd a4, 32(t0)
    ld a5, 40(a1)
    sd a5, 40(t0)
    ld a6, 48(a1)
    sd a6, 48(t0)
    ld a7, 56(a1)
    sd a7, 56(t0)
    ld t4, 64(a1)
    sd t4, 64(t0)
    ld t5, 72(a1)
    sd t5, 72(t0)
    ld t6, 80(a1)
    sd t6, 80(t0)
    ld a3, 88(a1)
    sd a3, 88(t0)
    ld a4, 96(a1)
    sd a4, 96(t0)
    ld a5, 104(a1)
    sd a5, 104(t0)
    ld a6, 112(a1)
    sd a6, 112(t0)
    ld a7, 120(a1)
    sd a7, 120(t0)
    ld t4, 128(a1)
    sd t4, 128(t0)
    ld t5, 136(a1)
    sd t5, 136(t0)
    ld t6, 144(a1)
    sd t6, 144(t0)
    ld a3, 152(a1)
    sd a3, 152(t0)
    ld a4, 160(a1)
    sd a4, 160(t0)
    ld a5, 168(a1)
    sd a5, 168(t0)
    ld a6, 176(a1)
    sd a6, 176(t0)
    ld a7, 184(a1)
    sd a7, 184(t0)
    ld t4, 192(a1)
    sd t4, 192(t0)
    ld t5, 200(a1)
    sd t5, 200(t0)
    ld t6, 208(a1)
    sd t6, 208(t0)
    ld a3, 216(a1)
    sd a3, 216(t0)
    ld a4, 224(a1)
    sd a4, 224(t0)
    ld a5, 232(a1)
    sd a5, 232(t0)
    ld a6, 240(a1)
    sd a6, 240(t0)
    ld a7, 248(a1)
    sd a7, 248(t0)
    ld t4, 256(a1)
    sd t4, 256(t0)
    ld t5, 264(a1)
    sd t5, 264(t0)
    ld t6, 272(a1)
    sd t6, 272(t0)
    ld a3, 280(a1)
    sd a3, 280(t0)
    ld a4, 288(a1)
    sd a4, 288(t0)
    ld a5, 296(a1)
    sd a5, 296(t0)
    ld a6, 304(a1)
    sd a6, 304(t0)
    ld a7, 312(a1)
    sd a7, 312(t0)
    ld t4, 320(a1)
    sd t4, 320(t0)
    ld t5, 328(a1)
    sd t5, 328(t0)
    ld t6, 336(a1)
    sd t6, 336(t0)
    ld a3, 344(a1)
    sd a3, 344(t0)
    ld a4, 352(a1)
    sd a4, 352(t0)
    ld a5, 360(a1)
    sd a5, 360(t0)
    ld a6, 368(a1)
    sd a6, 368(t0)
    ld a7, 376(a1)
    sd a7, 376(t0)
    ld t4, 384(a1)
    sd t4, 384(t0)
    ld t5, 392(a1)
    sd t5, 392(t0)
    ld t6, 400(a1)
    sd t6, 400(t0)
    ld a3, 408(a1)
    sd a3, 408(t0)
    ld a4, 416(a1)
    sd a4, 416(t0)
    ld a5, 424(a1)
    sd a5, 424(t0)
    ld a6, 432(a1)
    sd a6, 432(t0)
    ld a7, 440(a1)
    sd a7, 440(t0)
    ld t4, 448(a1)
    sd t4, 448(t0)
    ld t5, 456(a1)
    sd t5, 456(t0)
    ld t6, 464(a1)
    sd t6, 464(t0)
    ld a3, 472(a1)
    sd a3, 472(t0)
    ld a4, 480(a1)
    sd a4, 480(t0)
    ld a5, 488(a1)
    sd a5, 488(t0)
    ld a6, 496(a1)
    sd a6, 496(t0)
    ld a7, 504(a1)
    sd a7, 504(t0)
    addi a1, a1, 512
    addi t0, t0, 512
    addi a2, a2, -512
    bgeu a2, t3, .Lmc_block
.Lmc_words:
    li t3, 8
    bltu a2, t3, .Lmc_tail
.Lmc_word:
    ld t2, 0(a1)
    sd t2, 0(t0)
    addi a1, a1, 8
    addi t0, t0, 8
    addi a2, a2, -8
    bgeu a2, t3, .Lmc_word
    beqz a2, .Lmc_done
    j .Lmc_tail

.Lmc_misaligned:
    andi t3, t0, 7
    beqz t3, .Lmc_shift_setup
.Lmc_mis_peel:
    lbu t2, 0(a1)
    sb t2, 0(t0)
    addi a1, a1, 1
    addi t0, t0, 1
    addi a2, a2, -1
    andi t3, t0, 7
    bnez t3, .Lmc_mis_peel
    beqz a2, .Lmc_done
.Lmc_shift_setup:
    andi t3, a1, 7
    sub t1, a1, t3
    slli t3, t3, 3
    li t4, 64
    sub t4, t4, t3
    ld t5, 0(t1)
    li a3, 72
    bltu a2, a3, .Lmc_shift_words_setup
.Lmc_shift_block:
    ld t6, 8(t1)
    srl a4, t5, t3
    sll a5, t6, t4
    or a4, a4, a5
    sd a4, 0(t0)
    ld t5, 16(t1)
    srl a4, t6, t3
    sll a5, t5, t4
    or a4, a4, a5
    sd a4, 8(t0)
    ld t6, 24(t1)
    srl a4, t5, t3
    sll a5, t6, t4
    or a4, a4, a5
    sd a4, 16(t0)
    ld t5, 32(t1)
    srl a4, t6, t3
    sll a5, t5, t4
    or a4, a4, a5
    sd a4, 24(t0)
    ld t6, 40(t1)
    srl a4, t5, t3
    sll a5, t6, t4
    or a4, a4, a5
    sd a4, 32(t0)
    ld t5, 48(t1)
    srl a4, t6, t3
    sll a5, t5, t4
    or a4, a4, a5
    sd a4, 40(t0)
    ld t6, 56(t1)
    srl a4, t5, t3
    sll a5, t6, t4
    or a4, a4, a5
    sd a4, 48(t0)
    ld t5, 64(t1)
    srl a4, t6, t3
    sll a5, t5, t4
    or a4, a4, a5
    sd a4, 56(t0)
    addi t1, t1, 64
    addi t0, t0, 64
    addi a2, a2, -64
    bgeu a2, a3, .Lmc_shift_block
.Lmc_shift_words_setup:
    li a3, 16
    bltu a2, a3, .Lmc_shift_tail
.Lmc_shift_word:
    ld t6, 8(t1)
    srl a4, t5, t3
    sll a5, t6, t4
    or a4, a4, a5
    sd a4, 0(t0)
    mv t5, t6
    addi t1, t1, 8
    addi t0, t0, 8
    addi a2, a2, -8
    bgeu a2, a3, .Lmc_shift_word
.Lmc_shift_tail:
    srli t3, t3, 3
    add a1, t1, t3
.Lmc_tail:
    beqz a2, .Lmc_done
.Lmc_tail_loop:
    lbu t2, 0(a1)
    sb t2, 0(t0)
    addi a1, a1, 1
    addi t0, t0, 1
    addi a2, a2, -1
    bnez a2, .Lmc_tail_loop
.Lmc_done:
    ret
.size __wrap_memcpy, .-__wrap_memcpy


.p2align 2
.section .text.mem_is_zero,"ax"
.global mem_is_zero
.type mem_is_zero, @function
mem_is_zero:
    li t0, 0
    li t1, 64
.Lz_rv_block:
    bltu a1, t1, .Lz_rv_words
    ld t2, 0(a0)
    ld t3, 8(a0)
    or t2, t2, t3
    or t0, t0, t2
    ld t4, 16(a0)
    ld t5, 24(a0)
    or t4, t4, t5
    or t0, t0, t4
    ld t6, 32(a0)
    ld a2, 40(a0)
    or t6, t6, a2
    or t0, t0, t6
    ld a3, 48(a0)
    ld a4, 56(a0)
    or a3, a3, a4
    or t0, t0, a3
    addi a0, a0, 64
    addi a1, a1, -64
    bnez t0, .Lz_rv_false
    j .Lz_rv_block
.Lz_rv_words:
    li t1, 8
.Lz_rv_word:
    bltu a1, t1, .Lz_rv_tail
    ld t2, 0(a0)
    or t0, t0, t2
    bnez t0, .Lz_rv_false
    addi a0, a0, 8
    addi a1, a1, -8
    j .Lz_rv_word
.Lz_rv_tail:
    beqz a1, .Lz_rv_done
    lbu t2, 0(a0)
    or t0, t0, t2
    bnez t0, .Lz_rv_false
    addi a0, a0, 1
    addi a1, a1, -1
    j .Lz_rv_tail
.Lz_rv_false:
    li a0, 0
    ret
.Lz_rv_done:
    li a0, 1
    ret
.size mem_is_zero, .-mem_is_zero
