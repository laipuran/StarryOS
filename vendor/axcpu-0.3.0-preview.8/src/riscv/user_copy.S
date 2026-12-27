/* Modified by Team 又是内核 (2026) from axcpu 0.3.0-preview.8 (crates.io). */
// Ref: https://elixir.bootlin.com/linux/v6.16/source/arch/riscv/lib/uaccess.S

.macro fixup op rs2 rs1 off
100:
    \op \rs2, \rs1, \off
    _asm_extable 100b, .Lerr_copy_user
.endm

.macro LB rd, rs, off
    lb \rd, \off(\rs)
.endm
.macro SB rs, rd, off
    sb \rs, \off(\rd)
.endm

.macro fixup_err op rs2 rs1 off target
100:
    \op \rs2, \rs1, \off
    _asm_extable 100b, \target
.endm

/*
 * Copy one aligned 8*XLENB block, preserving the existing "load all words,
 * then store all words" order and a single fixup target per block. The
 * target is chosen by the caller so that a fault reports the same remaining
 * count as when this block is executed by the 8*XLENB loop.
 */
.macro word_copy_8 err, o0, o1, o2, o3, o4, o5, o6, o7
    fixup_err LDR a4, a1, \o0, \err
    fixup_err LDR a5, a1, \o1, \err
    fixup_err LDR a6, a1, \o2, \err
    fixup_err LDR a7, a1, \o3, \err
    fixup_err LDR t1, a1, \o4, \err
    fixup_err LDR t2, a1, \o5, \err
    fixup_err LDR t3, a1, \o6, \err
    fixup_err LDR t4, a1, \o7, \err
    fixup_err STR a4, a0, \o0, \err
    fixup_err STR a5, a0, \o1, \err
    fixup_err STR a6, a0, \o2, \err
    fixup_err STR a7, a0, \o3, \err
    fixup_err STR t1, a0, \o4, \err
    fixup_err STR t2, a0, \o5, \err
    fixup_err STR t3, a0, \o6, \err
    fixup_err STR t4, a0, \o7, \err
.endm

.section .text
.global user_copy
user_copy:
    /*
     * Save the terminal address which will be used to compute the number
     * of bytes copied in case of a fixup exception.
     */
    add     t5, a0, a2

    /*
     * Register allocation for code below:
     * a0 - start of uncopied dst
     * a1 - start of uncopied src
     * a2 - size
     * t0 - end of uncopied dst
     */
    add     t0, a0, a2

    /*
     * Use byte copy only if too small.
     * XLENB holds 4 for RV32 and 8 for RV64
     */
    li      a3, 9*XLENB-1 /* size must >= (word_copy REG_Side + XLENB-1) */
    bltu    a2, a3, .Lsmall_copy

    /* Fast path when both user pointers are already word-aligned. */
    or      a3, a0, a1
    andi    a3, a3, XLENB-1
    beqz    a3, .Lword_copy

    /*
     * Copy first bytes until dst is aligned to word boundary.
     * a0 - start of dst
     * t1 - start of aligned dst
     */
    addi    t1, a0, XLENB-1
    andi    t1, t1, ~(XLENB-1)
    /* dst is already aligned, skip */
    beq     a0, t1, .Lskip_align_dst
1:
    /* a5 - one byte for copying data */
    fixup   LB  a5, a1, 0
    addi    a1, a1, 1   /* src */
    fixup   SB  a5, a0, 0
    addi    a0, a0, 1   /* dst */
    bltu    a0, t1, 1b  /* t1 - start of aligned dst */

.Lskip_align_dst:
    /*
     * Now dst is aligned.
     * Use shift-copy if src is misaligned.
     * Use word-copy if both src and dst are aligned because
     * can not use shift-copy which do not require shifting
     */
    /* a1 - start of src */
    andi    a3, a1, XLENB-1
    bnez    a3, .Lshift_copy

.Lword_copy:
        /*
     * Both src and dst are aligned, unrolled word copy
     *
     * a0 - start of aligned dst
     * a1 - start of aligned src
     * t0 - end of aligned dst
     */
    addi    t0, t0, -(8*XLENB) /* not to over run */
    /*
     * Unroll eight 8*XLENB blocks (64*XLENB bytes) per iteration when
     * enough bytes remain. Each block keeps its own fixup target so a
     * fault reports the same remaining count as a fault in the 8*XLENB
     * loop.
     */
    addi    a3, a0, 56*XLENB /* a0 + 7*8*XLENB */
    bltu    t0, a3, .Lword_copy_block_check
    addi    a3, t0, -(56*XLENB) /* end - 64*XLENB */
.Lword_copy_unrolled:
    word_copy_8 .Lerr_copy_user, 0, 1, 2, 3, 4, 5, 6, 7
    word_copy_8 .Lerr_word_8, 8, 9, 10, 11, 12, 13, 14, 15
    word_copy_8 .Lerr_word_16, 16, 17, 18, 19, 20, 21, 22, 23
    word_copy_8 .Lerr_word_24, 24, 25, 26, 27, 28, 29, 30, 31
    word_copy_8 .Lerr_word_32, 32, 33, 34, 35, 36, 37, 38, 39
    word_copy_8 .Lerr_word_40, 40, 41, 42, 43, 44, 45, 46, 47
    word_copy_8 .Lerr_word_48, 48, 49, 50, 51, 52, 53, 54, 55
    word_copy_8 .Lerr_word_56, 56, 57, 58, 59, 60, 61, 62, 63
    addi    a0, a0, 64*XLENB
    addi    a1, a1, 64*XLENB
    bleu    a0, a3, .Lword_copy_unrolled

.Lword_copy_block_check:
    bgtu    a0, t0, .Lword_copy_done
.Lword_copy_block:
    word_copy_8 .Lerr_copy_user, 0, 1, 2, 3, 4, 5, 6, 7
    addi    a0, a0, 8*XLENB
    addi    a1, a1, 8*XLENB
    bleu    a0, t0, .Lword_copy_block

.Lword_copy_done:

    addi    t0, t0, 8*XLENB /* revert to original value */
    j   .Lword_tail

.Lsmall_copy:
    /* Small aligned copies still benefit from word-width accesses. */
    or      a3, a0, a1
    andi    a3, a3, XLENB-1
    bnez    a3, .Lbyte_copy_tail

.Lword_tail:
    sub     a3, t0, a0
    li      a4, XLENB
    bltu    a3, a4, .Lbyte_copy_tail
.Lword_tail_loop:
    fixup   LDR a5, a1, 0
    fixup   STR a5, a0, 0
    addi    a0, a0, XLENB
    addi    a1, a1, XLENB
    sub     a3, t0, a0
    bgeu    a3, a4, .Lword_tail_loop
    j   .Lbyte_copy_tail

.Lshift_copy:

    /*
     * Word copy with shifting.
     * For misaligned copy we still perform aligned word copy, but
     * we need to use the value fetched from the previous iteration and
     * do some shifts.
     * This is safe because reading is less than a word size.
     *
     * a0 - start of aligned dst
     * a1 - start of src
     * a3 - a1 & mask:(XLENB-1)
     * t0 - end of uncopied dst
     * t1 - end of aligned dst
     */
    /* calculating aligned word boundary for dst */
    andi    t1, t0, ~(XLENB-1)
    /* Converting unaligned src to aligned src */
    andi    a1, a1, ~(XLENB-1)

    /*
     * Calculate shifts
     * t3 - prev shift
     * t4 - current shift
     */
    slli    t3, a3, 3 /* converting bytes in a3 to bits */
    li  a5, XLENB*8
    sub t4, a5, t3

    /* Load the first word to combine with second word */
    fixup   LDR a5, a1, 0

    /* Unrolled 64-byte shifting copy. Entry guarantees at least 64 bytes. */
.Lshift_block:
    fixup_err LDR a6, a1, 1, .Lerr_copy_user
    srl a4, a5, t3
    sll a2, a6, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 0, .Lerr_copy_user
    fixup_err LDR a5, a1, 2, .Lerr_shift_8
    srl a4, a6, t3
    sll a2, a5, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 1, .Lerr_shift_8
    fixup_err LDR a6, a1, 3, .Lerr_shift_16
    srl a4, a5, t3
    sll a2, a6, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 2, .Lerr_shift_16
    fixup_err LDR a5, a1, 4, .Lerr_shift_24
    srl a4, a6, t3
    sll a2, a5, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 3, .Lerr_shift_24
    fixup_err LDR a6, a1, 5, .Lerr_shift_32
    srl a4, a5, t3
    sll a2, a6, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 4, .Lerr_shift_32
    fixup_err LDR a5, a1, 6, .Lerr_shift_40
    srl a4, a6, t3
    sll a2, a5, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 5, .Lerr_shift_40
    fixup_err LDR a6, a1, 7, .Lerr_shift_48
    srl a4, a5, t3
    sll a2, a6, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 6, .Lerr_shift_48
    fixup_err LDR a5, a1, 8, .Lerr_shift_56
    srl a4, a6, t3
    sll a2, a5, t4
    or a4, a4, a2
    fixup_err STR a4, a0, 7, .Lerr_shift_56
    addi    a0, a0, 8*XLENB
    addi    a1, a1, 8*XLENB
    addi    a7, a0, 8*XLENB
    bleu    a7, t1, .Lshift_block
    bgeu    a0, t1, .Lshift_done
.Lshift_word_loop:
    srl a4, a5, t3
    fixup   LDR a5, a1, 1
    addi    a1, a1, XLENB
    sll a2, a5, t4
    or  a2, a2, a4
    fixup   STR a2, a0, 0
    addi    a0, a0, XLENB
    bltu    a0, t1, .Lshift_word_loop
.Lshift_done:

    /* Revert src to original unaligned value  */
    add a1, a1, a3

.Lbyte_copy_tail:
    /*
     * Byte copy anything left.
     *
     * a0 - start of remaining dst
     * a1 - start of remaining src
     * t0 - end of remaining dst
     */
    bgeu    a0, t0, .Lout_copy_user  /* check if end of copy */
4:
    fixup   LB  a5, a1, 0
    addi    a1, a1, 1   /* src */
    fixup   SB  a5, a0, 0
    addi    a0, a0, 1   /* dst */
    bltu    a0, t0, 4b  /* t0 - end of dst */

.Lout_copy_user:
    li  a0, 0
    ret
.Lerr_shift_8:
    addi a0, a0, 1*XLENB
    j .Lerr_copy_user
.Lerr_shift_16:
    addi a0, a0, 2*XLENB
    j .Lerr_copy_user
.Lerr_shift_24:
    addi a0, a0, 3*XLENB
    j .Lerr_copy_user
.Lerr_shift_32:
    addi a0, a0, 4*XLENB
    j .Lerr_copy_user
.Lerr_shift_40:
    addi a0, a0, 5*XLENB
    j .Lerr_copy_user
.Lerr_shift_48:
    addi a0, a0, 6*XLENB
    j .Lerr_copy_user
.Lerr_shift_56:
    addi a0, a0, 7*XLENB
    j .Lerr_copy_user
.Lerr_copy_user:
    sub a0, t5, a0
    ret
.Lerr_word_8:
    addi a0, a0, 8*XLENB
    j .Lerr_copy_user
.Lerr_word_16:
    addi a0, a0, 16*XLENB
    j .Lerr_copy_user
.Lerr_word_24:
    addi a0, a0, 24*XLENB
    j .Lerr_copy_user
.Lerr_word_32:
    addi a0, a0, 32*XLENB
    j .Lerr_copy_user
.Lerr_word_40:
    addi a0, a0, 40*XLENB
    j .Lerr_copy_user
.Lerr_word_48:
    addi a0, a0, 48*XLENB
    j .Lerr_copy_user
.Lerr_word_56:
    addi a0, a0, 56*XLENB
    j .Lerr_copy_user
