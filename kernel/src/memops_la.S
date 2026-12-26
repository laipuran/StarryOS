// Linker-wrapped kernel memcpy/memset for LA64. These keep a0 as the return
// value. Wide scalar accesses are only issued when both pointers are naturally
// aligned (non-UAL safe); misaligned copies use an aligned-destination shift
// loop. Aligned memcpy uses LSX with vr0-vr3 saved and restored on the stack,
// and the context switch saves the full vector register state.

.p2align 2
.section .text.__wrap_memset,"ax"
.global __wrap_memset
.type __wrap_memset, @function
__wrap_memset:
    move $t0, $a0
    beqz $a2, .Lms_done
    andi $t1, $a1, 0xff
    ori $t3, $zero, 8
    bltu $a2, $t3, .Lms_tail
    slli.d $t2, $t1, 8
    or $t1, $t1, $t2
    slli.d $t2, $t1, 16
    or $t1, $t1, $t2
    slli.d $t2, $t1, 32
    or $t1, $t1, $t2
.Lms_align:
    andi $t3, $t0, 7
    beqz $t3, .Lms_blocks
    st.b $t1, $t0, 0
    addi.d $t0, $t0, 1
    addi.d $a2, $a2, -1
    b .Lms_align
.Lms_blocks:
    ori $t3, $zero, 128
    bltu $a2, $t3, .Lms_words
.Lms_block:
    .irp off, 0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120
    st.d $t1, $t0, \off
    .endr
    addi.d $t0, $t0, 128
    addi.d $a2, $a2, -128
    bgeu $a2, $t3, .Lms_block
.Lms_words:
    ori $t3, $zero, 8
    bltu $a2, $t3, .Lms_tail
.Lms_word:
    st.d $t1, $t0, 0
    addi.d $t0, $t0, 8
    addi.d $a2, $a2, -8
    bgeu $a2, $t3, .Lms_word
.Lms_tail:
    beqz $a2, .Lms_done
.Lms_tail_loop:
    st.b $t1, $t0, 0
    addi.d $t0, $t0, 1
    addi.d $a2, $a2, -1
    bnez $a2, .Lms_tail_loop
.Lms_done:
    ret
.size __wrap_memset, .-__wrap_memset

.p2align 2
.section .text.__wrap_memcpy,"ax"
.global __wrap_memcpy
.type __wrap_memcpy, @function
__wrap_memcpy:
    move $t0, $a0
    beqz $a2, .Lmc_done
    or $t1, $a0, $a1
    andi $t1, $t1, 15
    bnez $t1, .Lmc_try_unaligned
.Lmc_vec_check:
    ori $t3, $zero, 128
    bltu $a2, $t3, .Lmc_scalar
    addi.d $sp, $sp, -64
    vst $vr0, $sp, 0
    vst $vr1, $sp, 16
    vst $vr2, $sp, 32
    vst $vr3, $sp, 48
.Lmc_vec128:
    vld $vr0, $a1, 0
    vst $vr0, $t0, 0
    vld $vr1, $a1, 16
    vst $vr1, $t0, 16
    vld $vr2, $a1, 32
    vst $vr2, $t0, 32
    vld $vr3, $a1, 48
    vst $vr3, $t0, 48
    vld $vr0, $a1, 64
    vst $vr0, $t0, 64
    vld $vr1, $a1, 80
    vst $vr1, $t0, 80
    vld $vr2, $a1, 96
    vst $vr2, $t0, 96
    vld $vr3, $a1, 112
    vst $vr3, $t0, 112
    addi.d $a1, $a1, 128
    addi.d $t0, $t0, 128
    addi.d $a2, $a2, -128
    ori $t3, $zero, 128
    bgeu $a2, $t3, .Lmc_vec128
    vld $vr0, $sp, 0
    vld $vr1, $sp, 16
    vld $vr2, $sp, 32
    vld $vr3, $sp, 48
    addi.d $sp, $sp, 64
.Lmc_try_unaligned:
    ori $t8, $zero, 128
    bltu $a2, $t8, .Lmc_scalar

    andi $t8, $t0, 15
    beqz $t8, .Lmc_u_dst_aligned
    sub.d $t8, $zero, $t8
    andi $t8, $t8, 15
.Lmc_u_peel:
    ld.bu $t1, $a1, 0
    st.b $t1, $t0, 0
    addi.d $t0, $t0, 1
    addi.d $a1, $a1, 1
    addi.d $a2, $a2, -1
    addi.d $t8, $t8, -1
    bnez $t8, .Lmc_u_peel
.Lmc_u_dst_aligned:
    andi $t3, $a1, 15
    beqz $t3, .Lmc_vec_check
    ori $t8, $zero, 8
    beq $t3, $t8, .Lmc_scalar
    ori $t8, $zero, 128
    bltu $a2, $t8, .Lmc_scalar

    addi.d $sp, $sp, -64
    vst $vr0, $sp, 0
    vst $vr1, $sp, 16
    vst $vr2, $sp, 32
    vst $vr3, $sp, 48

    la.local $t5, .Lmc_vshuf_masks
    slli.d $t3, $t3, 4
    add.d $t5, $t5, $t3
    vld $vr0, $t5, 0

    srli.d $t4, $a1, 4
    slli.d $t4, $t4, 4
    vld $vr1, $t4, 0
    vld $vr2, $t4, 16

.Lmc_u_loop:
    vshuf.b $vr3, $vr2, $vr1, $vr0
    vst $vr3, $t0, 0
    vld $vr1, $t4, 32
    vshuf.b $vr3, $vr1, $vr2, $vr0
    vst $vr3, $t0, 16
    vld $vr2, $t4, 48
    vshuf.b $vr3, $vr2, $vr1, $vr0
    vst $vr3, $t0, 32
    vld $vr1, $t4, 64
    vshuf.b $vr3, $vr1, $vr2, $vr0
    vst $vr3, $t0, 48
    vld $vr2, $t4, 80
    addi.d $t0, $t0, 64
    addi.d $a1, $a1, 64
    addi.d $t4, $t4, 64
    addi.d $a2, $a2, -64
    ori $t8, $zero, 128
    bgeu $a2, $t8, .Lmc_u_loop

    vld $vr0, $sp, 0
    vld $vr1, $sp, 16
    vld $vr2, $sp, 32
    vld $vr3, $sp, 48
    addi.d $sp, $sp, 64
    b .Lmc_scalar

.Lmc_scalar:
    ori $t3, $zero, 16
    bltu $a2, $t3, .Lmc_tail
    xor $t3, $t0, $a1
    andi $t3, $t3, 7
    bnez $t3, .Lmc_misaligned
    andi $t3, $t0, 7
    beqz $t3, .Lmc_aligned
.Lmc_peel:
    ld.bu $t2, $a1, 0
    st.b $t2, $t0, 0
    addi.d $a1, $a1, 1
    addi.d $t0, $t0, 1
    addi.d $a2, $a2, -1
    andi $t3, $t0, 7
    bnez $t3, .Lmc_peel
    beqz $a2, .Lmc_done
.Lmc_aligned:
    ori $t3, $zero, 512
    bltu $a2, $t3, .Lmc_words
.Lmc_block:
    ld.d $t1, $a1, 0
    st.d $t1, $t0, 0
    ld.d $t2, $a1, 8
    st.d $t2, $t0, 8
    ld.d $t4, $a1, 16
    st.d $t4, $t0, 16
    ld.d $t5, $a1, 24
    st.d $t5, $t0, 24
    ld.d $t6, $a1, 32
    st.d $t6, $t0, 32
    ld.d $t7, $a1, 40
    st.d $t7, $t0, 40
    ld.d $t8, $a1, 48
    st.d $t8, $t0, 48
    ld.d $a3, $a1, 56
    st.d $a3, $t0, 56
    ld.d $t1, $a1, 64
    st.d $t1, $t0, 64
    ld.d $t2, $a1, 72
    st.d $t2, $t0, 72
    ld.d $t4, $a1, 80
    st.d $t4, $t0, 80
    ld.d $t5, $a1, 88
    st.d $t5, $t0, 88
    ld.d $t6, $a1, 96
    st.d $t6, $t0, 96
    ld.d $t7, $a1, 104
    st.d $t7, $t0, 104
    ld.d $t8, $a1, 112
    st.d $t8, $t0, 112
    ld.d $a3, $a1, 120
    st.d $a3, $t0, 120
    ld.d $t1, $a1, 128
    st.d $t1, $t0, 128
    ld.d $t2, $a1, 136
    st.d $t2, $t0, 136
    ld.d $t4, $a1, 144
    st.d $t4, $t0, 144
    ld.d $t5, $a1, 152
    st.d $t5, $t0, 152
    ld.d $t6, $a1, 160
    st.d $t6, $t0, 160
    ld.d $t7, $a1, 168
    st.d $t7, $t0, 168
    ld.d $t8, $a1, 176
    st.d $t8, $t0, 176
    ld.d $a3, $a1, 184
    st.d $a3, $t0, 184
    ld.d $t1, $a1, 192
    st.d $t1, $t0, 192
    ld.d $t2, $a1, 200
    st.d $t2, $t0, 200
    ld.d $t4, $a1, 208
    st.d $t4, $t0, 208
    ld.d $t5, $a1, 216
    st.d $t5, $t0, 216
    ld.d $t6, $a1, 224
    st.d $t6, $t0, 224
    ld.d $t7, $a1, 232
    st.d $t7, $t0, 232
    ld.d $t8, $a1, 240
    st.d $t8, $t0, 240
    ld.d $a3, $a1, 248
    st.d $a3, $t0, 248
    ld.d $t1, $a1, 256
    st.d $t1, $t0, 256
    ld.d $t2, $a1, 264
    st.d $t2, $t0, 264
    ld.d $t4, $a1, 272
    st.d $t4, $t0, 272
    ld.d $t5, $a1, 280
    st.d $t5, $t0, 280
    ld.d $t6, $a1, 288
    st.d $t6, $t0, 288
    ld.d $t7, $a1, 296
    st.d $t7, $t0, 296
    ld.d $t8, $a1, 304
    st.d $t8, $t0, 304
    ld.d $a3, $a1, 312
    st.d $a3, $t0, 312
    ld.d $t1, $a1, 320
    st.d $t1, $t0, 320
    ld.d $t2, $a1, 328
    st.d $t2, $t0, 328
    ld.d $t4, $a1, 336
    st.d $t4, $t0, 336
    ld.d $t5, $a1, 344
    st.d $t5, $t0, 344
    ld.d $t6, $a1, 352
    st.d $t6, $t0, 352
    ld.d $t7, $a1, 360
    st.d $t7, $t0, 360
    ld.d $t8, $a1, 368
    st.d $t8, $t0, 368
    ld.d $a3, $a1, 376
    st.d $a3, $t0, 376
    ld.d $t1, $a1, 384
    st.d $t1, $t0, 384
    ld.d $t2, $a1, 392
    st.d $t2, $t0, 392
    ld.d $t4, $a1, 400
    st.d $t4, $t0, 400
    ld.d $t5, $a1, 408
    st.d $t5, $t0, 408
    ld.d $t6, $a1, 416
    st.d $t6, $t0, 416
    ld.d $t7, $a1, 424
    st.d $t7, $t0, 424
    ld.d $t8, $a1, 432
    st.d $t8, $t0, 432
    ld.d $a3, $a1, 440
    st.d $a3, $t0, 440
    ld.d $t1, $a1, 448
    st.d $t1, $t0, 448
    ld.d $t2, $a1, 456
    st.d $t2, $t0, 456
    ld.d $t4, $a1, 464
    st.d $t4, $t0, 464
    ld.d $t5, $a1, 472
    st.d $t5, $t0, 472
    ld.d $t6, $a1, 480
    st.d $t6, $t0, 480
    ld.d $t7, $a1, 488
    st.d $t7, $t0, 488
    ld.d $t8, $a1, 496
    st.d $t8, $t0, 496
    ld.d $a3, $a1, 504
    st.d $a3, $t0, 504
    addi.d $a1, $a1, 512
    addi.d $t0, $t0, 512
    addi.d $a2, $a2, -512
    ori $t3, $zero, 512
    bgeu $a2, $t3, .Lmc_block
.Lmc_words:
    ori $t3, $zero, 8
    bltu $a2, $t3, .Lmc_tail
.Lmc_word:
    ld.d $t2, $a1, 0
    st.d $t2, $t0, 0
    addi.d $a1, $a1, 8
    addi.d $t0, $t0, 8
    addi.d $a2, $a2, -8
    bgeu $a2, $t3, .Lmc_word
    beqz $a2, .Lmc_done
    b .Lmc_tail

.Lmc_misaligned:
    andi $t3, $t0, 7
    beqz $t3, .Lmc_shift_setup
.Lmc_mis_peel:
    ld.bu $t2, $a1, 0
    st.b $t2, $t0, 0
    addi.d $a1, $a1, 1
    addi.d $t0, $t0, 1
    addi.d $a2, $a2, -1
    andi $t3, $t0, 7
    bnez $t3, .Lmc_mis_peel
    beqz $a2, .Lmc_done
.Lmc_shift_setup:
    andi $t3, $a1, 7
    sub.d $t1, $a1, $t3
    slli.d $t3, $t3, 3
    ori $t4, $zero, 64
    sub.d $t4, $t4, $t3
    ld.d $t5, $t1, 0
    ori $a3, $zero, 72
    bltu $a2, $a3, .Lmc_shift_words_setup
.Lmc_shift_block:
    ld.d $t6, $t1, 8
    srl.d $a4, $t5, $t3
    sll.d $a5, $t6, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 0
    ld.d $t5, $t1, 16
    srl.d $a4, $t6, $t3
    sll.d $a5, $t5, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 8
    ld.d $t6, $t1, 24
    srl.d $a4, $t5, $t3
    sll.d $a5, $t6, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 16
    ld.d $t5, $t1, 32
    srl.d $a4, $t6, $t3
    sll.d $a5, $t5, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 24
    ld.d $t6, $t1, 40
    srl.d $a4, $t5, $t3
    sll.d $a5, $t6, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 32
    ld.d $t5, $t1, 48
    srl.d $a4, $t6, $t3
    sll.d $a5, $t5, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 40
    ld.d $t6, $t1, 56
    srl.d $a4, $t5, $t3
    sll.d $a5, $t6, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 48
    ld.d $t5, $t1, 64
    srl.d $a4, $t6, $t3
    sll.d $a5, $t5, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 56
    addi.d $t1, $t1, 64
    addi.d $t0, $t0, 64
    addi.d $a2, $a2, -64
    bgeu $a2, $a3, .Lmc_shift_block
.Lmc_shift_words_setup:
    ori $a3, $zero, 16
    bltu $a2, $a3, .Lmc_shift_tail
.Lmc_shift_word:
    ld.d $t6, $t1, 8
    srl.d $a4, $t5, $t3
    sll.d $a5, $t6, $t4
    or $a4, $a4, $a5
    st.d $a4, $t0, 0
    move $t5, $t6
    addi.d $t1, $t1, 8
    addi.d $t0, $t0, 8
    addi.d $a2, $a2, -8
    bgeu $a2, $a3, .Lmc_shift_word
.Lmc_shift_tail:
    srli.d $t3, $t3, 3
    add.d $a1, $t1, $t3
.Lmc_tail:
    beqz $a2, .Lmc_done
.Lmc_tail_loop:
    ld.bu $t2, $a1, 0
    st.b $t2, $t0, 0
    addi.d $a1, $a1, 1
    addi.d $t0, $t0, 1
    addi.d $a2, $a2, -1
    bnez $a2, .Lmc_tail_loop
.Lmc_done:
    ret
.size __wrap_memcpy, .-__wrap_memcpy

.section .rodata
.balign 16
.Lmc_vshuf_masks:
    .byte 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
    .byte 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16
    .byte 2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17
    .byte 3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18
    .byte 4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19
    .byte 5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20
    .byte 6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21
    .byte 7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22
    .byte 8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23
    .byte 9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24
    .byte 10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25
    .byte 11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26
    .byte 12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27
    .byte 13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28
    .byte 14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29
    .byte 15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30

.p2align 2
.section .text.mem_is_zero,"ax"
.global mem_is_zero
.type mem_is_zero, @function
mem_is_zero:
    move $t0, $zero
    ori $t1, $zero, 64
.Lz_la_block:
    bltu $a1, $t1, .Lz_la_words
    ld.d $t2, $a0, 0
    ld.d $t3, $a0, 8
    or $t2, $t2, $t3
    or $t0, $t0, $t2
    ld.d $t4, $a0, 16
    ld.d $t5, $a0, 24
    or $t4, $t4, $t5
    or $t0, $t0, $t4
    ld.d $t6, $a0, 32
    ld.d $t7, $a0, 40
    or $t6, $t6, $t7
    or $t0, $t0, $t6
    ld.d $t8, $a0, 48
    ld.d $a2, $a0, 56
    or $t8, $t8, $a2
    or $t0, $t0, $t8
    addi.d $a0, $a0, 64
    addi.d $a1, $a1, -64
    bnez $t0, .Lz_la_false
    b .Lz_la_block
.Lz_la_words:
    ori $t1, $zero, 8
.Lz_la_word:
    bltu $a1, $t1, .Lz_la_tail
    ld.d $t2, $a0, 0
    or $t0, $t0, $t2
    bnez $t0, .Lz_la_false
    addi.d $a0, $a0, 8
    addi.d $a1, $a1, -8
    b .Lz_la_word
.Lz_la_tail:
    beqz $a1, .Lz_la_done
    ld.bu $t2, $a0, 0
    or $t0, $t0, $t2
    bnez $t0, .Lz_la_false
    addi.d $a0, $a0, 1
    addi.d $a1, $a1, -1
    b .Lz_la_tail
.Lz_la_false:
    move $a0, $zero
    ret
.Lz_la_done:
    ori $a0, $zero, 1
    ret
.size mem_is_zero, .-mem_is_zero
