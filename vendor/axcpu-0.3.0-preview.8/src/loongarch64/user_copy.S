/* Modified by Team 又是内核 (2026) from axcpu 0.3.0-preview.8 (crates.io). */
.section .text
.global user_copy
/*
 * size_t user_copy(void *dst, const void *src, size_t size)
 *
 * $a2 always holds the number of bytes not yet successfully copied from the
 * current copy position. 16-byte aligned ranges use an LSX 512-byte block
 * loop that temporarily saves vr0-vr3 on the stack and restores them on every
 * return path, including fault fixups. 8-byte aligned ranges use an unrolled
 * scalar word loop. Ranges with differing destination/source alignment copy
 * a short prefix to 8-byte align dst, then use aligned shifts to assemble each
 * destination word before falling back to the byte tail. Aligned wide accesses
 * cannot cross a page boundary. Each load/store pair's fault fixup subtracts
 * its already-committed prefix before returning, preserving the copied prefix
 * and remaining count.
 */
user_copy:
	beqz	$a2, .Lreturn

	or	$t8, $a0, $a1
	andi	$t8, $t8, 15
	bnez	$t8, .Ltry_unaligned_vec
	li.d	$t8, 512
	bltu	$a2, $t8, .Lscalar_entry
.Laligned_vec_entry:
	addi.d	$sp, $sp, -64
	vst	$vr0, $sp, 0
	vst	$vr1, $sp, 16
	vst	$vr2, $sp, 32
	vst	$vr3, $sp, 48
.Lvec512:
.Lvld_0:
	vld	$vr0, $a1, 0
.Lvst_0:
	vst	$vr0, $a0, 0
.Lvld_1:
	vld	$vr1, $a1, 16
.Lvst_1:
	vst	$vr1, $a0, 16
.Lvld_2:
	vld	$vr2, $a1, 32
.Lvst_2:
	vst	$vr2, $a0, 32
.Lvld_3:
	vld	$vr3, $a1, 48
.Lvst_3:
	vst	$vr3, $a0, 48
.Lvld_4:
	vld	$vr0, $a1, 64
.Lvst_4:
	vst	$vr0, $a0, 64
.Lvld_5:
	vld	$vr1, $a1, 80
.Lvst_5:
	vst	$vr1, $a0, 80
.Lvld_6:
	vld	$vr2, $a1, 96
.Lvst_6:
	vst	$vr2, $a0, 96
.Lvld_7:
	vld	$vr3, $a1, 112
.Lvst_7:
	vst	$vr3, $a0, 112
.Lvld_8:
	vld	$vr0, $a1, 128
.Lvst_8:
	vst	$vr0, $a0, 128
.Lvld_9:
	vld	$vr1, $a1, 144
.Lvst_9:
	vst	$vr1, $a0, 144
.Lvld_10:
	vld	$vr2, $a1, 160
.Lvst_10:
	vst	$vr2, $a0, 160
.Lvld_11:
	vld	$vr3, $a1, 176
.Lvst_11:
	vst	$vr3, $a0, 176
.Lvld_12:
	vld	$vr0, $a1, 192
.Lvst_12:
	vst	$vr0, $a0, 192
.Lvld_13:
	vld	$vr1, $a1, 208
.Lvst_13:
	vst	$vr1, $a0, 208
.Lvld_14:
	vld	$vr2, $a1, 224
.Lvst_14:
	vst	$vr2, $a0, 224
.Lvld_15:
	vld	$vr3, $a1, 240
.Lvst_15:
	vst	$vr3, $a0, 240
.Lvld_16:
	vld	$vr0, $a1, 256
.Lvst_16:
	vst	$vr0, $a0, 256
.Lvld_17:
	vld	$vr1, $a1, 272
.Lvst_17:
	vst	$vr1, $a0, 272
.Lvld_18:
	vld	$vr2, $a1, 288
.Lvst_18:
	vst	$vr2, $a0, 288
.Lvld_19:
	vld	$vr3, $a1, 304
.Lvst_19:
	vst	$vr3, $a0, 304
.Lvld_20:
	vld	$vr0, $a1, 320
.Lvst_20:
	vst	$vr0, $a0, 320
.Lvld_21:
	vld	$vr1, $a1, 336
.Lvst_21:
	vst	$vr1, $a0, 336
.Lvld_22:
	vld	$vr2, $a1, 352
.Lvst_22:
	vst	$vr2, $a0, 352
.Lvld_23:
	vld	$vr3, $a1, 368
.Lvst_23:
	vst	$vr3, $a0, 368
.Lvld_24:
	vld	$vr0, $a1, 384
.Lvst_24:
	vst	$vr0, $a0, 384
.Lvld_25:
	vld	$vr1, $a1, 400
.Lvst_25:
	vst	$vr1, $a0, 400
.Lvld_26:
	vld	$vr2, $a1, 416
.Lvst_26:
	vst	$vr2, $a0, 416
.Lvld_27:
	vld	$vr3, $a1, 432
.Lvst_27:
	vst	$vr3, $a0, 432
.Lvld_28:
	vld	$vr0, $a1, 448
.Lvst_28:
	vst	$vr0, $a0, 448
.Lvld_29:
	vld	$vr1, $a1, 464
.Lvst_29:
	vst	$vr1, $a0, 464
.Lvld_30:
	vld	$vr2, $a1, 480
.Lvst_30:
	vst	$vr2, $a0, 480
.Lvld_31:
	vld	$vr3, $a1, 496
.Lvst_31:
	vst	$vr3, $a0, 496
	addi.d	$a2, $a2, -512
	addi.d	$a0, $a0, 512
	addi.d	$a1, $a1, 512
	bgeu	$a2, $t8, .Lvec512
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lscalar_entry

.Ltry_unaligned_vec:
	li.d	$t8, 128
	bltu	$a2, $t8, .Lscalar_entry

	andi	$t8, $a0, 15
	beqz	$t8, .Luvec_dst_aligned
	sub.d	$t8, $zero, $t8
	andi	$t8, $t8, 15
.Luvec_peel:
.Luvec_peel_ld:
	ld.b	$t0, $a1, 0
.Luvec_peel_st:
	st.b	$t0, $a0, 0
	addi.d	$a0, $a0, 1
	addi.d	$a1, $a1, 1
	addi.d	$a2, $a2, -1
	addi.d	$t8, $t8, -1
	bnez	$t8, .Luvec_peel
.Luvec_dst_aligned:
	andi	$t3, $a1, 15
	beqz	$t3, .Luvec_src_aligned
	andi	$t8, $t3, 7
	beqz	$t8, .Lscalar_entry
	li.d	$t8, 128
	bltu	$a2, $t8, .Lscalar_entry

	addi.d	$sp, $sp, -64
	vst	$vr0, $sp, 0
	vst	$vr1, $sp, 16
	vst	$vr2, $sp, 32
	vst	$vr3, $sp, 48

	la.local $t5, .Lvshuf_masks
	slli.d	$t3, $t3, 4
	add.d	$t5, $t5, $t3
	vld	$vr0, $t5, 0

	srli.d	$t4, $a1, 4
	slli.d	$t4, $t4, 4
.Luvec_vld_0:
	vld	$vr1, $t4, 0
.Luvec_vld_1:
	vld	$vr2, $t4, 16

.Luvec_loop:
	vshuf.b	$vr3, $vr2, $vr1, $vr0
.Luvec_vst_0:
	vst	$vr3, $a0, 0
.Luvec_vld_2:
	vld	$vr1, $t4, 32
	vshuf.b	$vr3, $vr1, $vr2, $vr0
.Luvec_vst_1:
	vst	$vr3, $a0, 16
.Luvec_vld_3:
	vld	$vr2, $t4, 48
	vshuf.b	$vr3, $vr2, $vr1, $vr0
.Luvec_vst_2:
	vst	$vr3, $a0, 32
.Luvec_vld_4:
	vld	$vr1, $t4, 64
	vshuf.b	$vr3, $vr1, $vr2, $vr0
.Luvec_vst_3:
	vst	$vr3, $a0, 48
.Luvec_vld_5:
	vld	$vr2, $t4, 80
	addi.d	$a0, $a0, 64
	addi.d	$a1, $a1, 64
	addi.d	$t4, $t4, 64
	addi.d	$a2, $a2, -64
	li.d	$t8, 128
	bgeu	$a2, $t8, .Luvec_loop

	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lscalar_entry

.Luvec_src_aligned:
	li.d	$t8, 512
	bltu	$a2, $t8, .Lscalar_entry
	b	.Laligned_vec_entry

.Luvec_fix0:
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	move	$a0, $a2
	jr	$ra
.Luvec_fix16:
	addi.d	$a2, $a2, -16
	b	.Luvec_fix0
.Luvec_fix32:
	addi.d	$a2, $a2, -32
	b	.Luvec_fix0
.Luvec_fix48:
	addi.d	$a2, $a2, -48
	b	.Luvec_fix0
.Luvec_fix64:
	addi.d	$a2, $a2, -64
	b	.Luvec_fix0

.Lscalar_entry:
	or	$t8, $a0, $a1
	andi	$t8, $t8, 7
	bnez	$t8, .Lunaligned_entry

	li.d	$t8, 256
	bltu	$a2, $t8, .Lword64_check

.Lword256:
.Lld_0:
	ld.d	$t0, $a1, 0
.Lst_0:
	st.d	$t0, $a0, 0
.Lld_1:
	ld.d	$t1, $a1, 8
.Lst_1:
	st.d	$t1, $a0, 8
.Lld_2:
	ld.d	$t2, $a1, 16
.Lst_2:
	st.d	$t2, $a0, 16
.Lld_3:
	ld.d	$t3, $a1, 24
.Lst_3:
	st.d	$t3, $a0, 24
.Lld_4:
	ld.d	$t4, $a1, 32
.Lst_4:
	st.d	$t4, $a0, 32
.Lld_5:
	ld.d	$t5, $a1, 40
.Lst_5:
	st.d	$t5, $a0, 40
.Lld_6:
	ld.d	$t6, $a1, 48
.Lst_6:
	st.d	$t6, $a0, 48
.Lld_7:
	ld.d	$t7, $a1, 56
.Lst_7:
	st.d	$t7, $a0, 56
.Lld_8:
	ld.d	$t0, $a1, 64
.Lst_8:
	st.d	$t0, $a0, 64
.Lld_9:
	ld.d	$t1, $a1, 72
.Lst_9:
	st.d	$t1, $a0, 72
.Lld_10:
	ld.d	$t2, $a1, 80
.Lst_10:
	st.d	$t2, $a0, 80
.Lld_11:
	ld.d	$t3, $a1, 88
.Lst_11:
	st.d	$t3, $a0, 88
.Lld_12:
	ld.d	$t4, $a1, 96
.Lst_12:
	st.d	$t4, $a0, 96
.Lld_13:
	ld.d	$t5, $a1, 104
.Lst_13:
	st.d	$t5, $a0, 104
.Lld_14:
	ld.d	$t6, $a1, 112
.Lst_14:
	st.d	$t6, $a0, 112
.Lld_15:
	ld.d	$t7, $a1, 120
.Lst_15:
	st.d	$t7, $a0, 120
.Lld_16:
	ld.d	$t0, $a1, 128
.Lst_16:
	st.d	$t0, $a0, 128
.Lld_17:
	ld.d	$t1, $a1, 136
.Lst_17:
	st.d	$t1, $a0, 136
.Lld_18:
	ld.d	$t2, $a1, 144
.Lst_18:
	st.d	$t2, $a0, 144
.Lld_19:
	ld.d	$t3, $a1, 152
.Lst_19:
	st.d	$t3, $a0, 152
.Lld_20:
	ld.d	$t4, $a1, 160
.Lst_20:
	st.d	$t4, $a0, 160
.Lld_21:
	ld.d	$t5, $a1, 168
.Lst_21:
	st.d	$t5, $a0, 168
.Lld_22:
	ld.d	$t6, $a1, 176
.Lst_22:
	st.d	$t6, $a0, 176
.Lld_23:
	ld.d	$t7, $a1, 184
.Lst_23:
	st.d	$t7, $a0, 184
.Lld_24:
	ld.d	$t0, $a1, 192
.Lst_24:
	st.d	$t0, $a0, 192
.Lld_25:
	ld.d	$t1, $a1, 200
.Lst_25:
	st.d	$t1, $a0, 200
.Lld_26:
	ld.d	$t2, $a1, 208
.Lst_26:
	st.d	$t2, $a0, 208
.Lld_27:
	ld.d	$t3, $a1, 216
.Lst_27:
	st.d	$t3, $a0, 216
.Lld_28:
	ld.d	$t4, $a1, 224
.Lst_28:
	st.d	$t4, $a0, 224
.Lld_29:
	ld.d	$t5, $a1, 232
.Lst_29:
	st.d	$t5, $a0, 232
.Lld_30:
	ld.d	$t6, $a1, 240
.Lst_30:
	st.d	$t6, $a0, 240
.Lld_31:
	ld.d	$t7, $a1, 248
.Lst_31:
	st.d	$t7, $a0, 248
	addi.d	$a2, $a2, -256
	addi.d	$a0, $a0, 256
	addi.d	$a1, $a1, 256
	bgeu	$a2, $t8, .Lword256

.Lword64_check:
	li.d	$t8, 64
	bltu	$a2, $t8, .Lword8_check

.Lword64:
.Lld_32:
	ld.d	$t0, $a1, 0
.Lst_32:
	st.d	$t0, $a0, 0
.Lld_33:
	ld.d	$t1, $a1, 8
.Lst_33:
	st.d	$t1, $a0, 8
.Lld_34:
	ld.d	$t2, $a1, 16
.Lst_34:
	st.d	$t2, $a0, 16
.Lld_35:
	ld.d	$t3, $a1, 24
.Lst_35:
	st.d	$t3, $a0, 24
.Lld_36:
	ld.d	$t4, $a1, 32
.Lst_36:
	st.d	$t4, $a0, 32
.Lld_37:
	ld.d	$t5, $a1, 40
.Lst_37:
	st.d	$t5, $a0, 40
.Lld_38:
	ld.d	$t6, $a1, 48
.Lst_38:
	st.d	$t6, $a0, 48
.Lld_39:
	ld.d	$t7, $a1, 56
.Lst_39:
	st.d	$t7, $a0, 56
	addi.d	$a2, $a2, -64
	addi.d	$a0, $a0, 64
	addi.d	$a1, $a1, 64
	bgeu	$a2, $t8, .Lword64

.Lword8_check:
	li.d	$t8, 8
	bltu	$a2, $t8, .Lbyte_copy

.Lword8:
.Lld_tail:
	ld.d	$t0, $a1, 0
.Lst_tail:
	st.d	$t0, $a0, 0
	addi.d	$a0, $a0, 8
	addi.d	$a1, $a1, 8
	addi.d	$a2, $a2, -8
	bgeu	$a2, $t8, .Lword8

	b	.Lbyte_copy

/*
 * Destination and source have different 8-byte alignment. Copy up to 7 prefix
 * bytes until dst is word aligned, then assemble aligned destination words
 * from two aligned source loads so every memory access stays naturally
 * aligned. a2 is decremented only after a whole word commits, so fixups for
 * the shift loop return the remaining count with the current word included.
 */
.Lunaligned_entry:
	li.d	$t8, 16
	bltu	$a2, $t8, .Lbyte_copy

	andi	$t8, $a0, 7
	beqz	$t8, .Lunalign_dst_done
	sub.d	$t8, $zero, $t8
	andi	$t8, $t8, 7
.Lunalign_dst_loop:
.Lald_ld:
	ld.b	$t0, $a1, 0
.Lald_st:
	st.b	$t0, $a0, 0
	addi.d	$a0, $a0, 1
	addi.d	$a1, $a1, 1
	addi.d	$a2, $a2, -1
	addi.d	$t8, $t8, -1
	bnez	$t8, .Lunalign_dst_loop

.Lunalign_dst_done:
	or	$t8, $a0, $a1
	andi	$t8, $t8, 7
	beqz	$t8, .Lscalar_entry

	andi	$a3, $a1, 7
	add.d	$t0, $a0, $a2
	srli.d	$t1, $t0, 3
	slli.d	$t1, $t1, 3
	srli.d	$a4, $a1, 3
	slli.d	$a4, $a4, 3
	slli.d	$t3, $a3, 3
	li.d	$t4, 64
	sub.d	$t4, $t4, $t3
.Lsh_first_load:
	ld.d	$t5, $a4, 0
.Lshift_loop:
	srl.d	$t7, $t5, $t3
.Lsh_next_load:
	ld.d	$t6, $a4, 8
	sll.d	$t5, $t6, $t4
	or	$t7, $t7, $t5
.Lsh_store:
	st.d	$t7, $a0, 0
	addi.d	$a0, $a0, 8
	addi.d	$a4, $a4, 8
	addi.d	$a2, $a2, -8
	move	$t5, $t6
	bltu	$a0, $t1, .Lshift_loop

	add.d	$a1, $a4, $a3

.Lbyte_copy:
	beqz	$a2, .Lreturn
.Lbyte_loop:
.Lld_byte:
	ld.b	$t0, $a1, 0
.Lst_byte:
	st.b	$t0, $a0, 0
	addi.d	$a0, $a0, 1
	addi.d	$a1, $a1, 1
	addi.d	$a2, $a2, -1
	bgtz	$a2, .Lbyte_loop

.Lreturn:
	move	$a0, $a2
	jr	$ra

.Lfix_0:
	addi.d	$a2, $a2, -0
	b	.Lreturn
	_asm_extable .Lld_0, .Lfix_0
	_asm_extable .Lst_0, .Lfix_0
.Lfix_1:
	addi.d	$a2, $a2, -8
	b	.Lreturn
	_asm_extable .Lld_1, .Lfix_1
	_asm_extable .Lst_1, .Lfix_1
.Lfix_2:
	addi.d	$a2, $a2, -16
	b	.Lreturn
	_asm_extable .Lld_2, .Lfix_2
	_asm_extable .Lst_2, .Lfix_2
.Lfix_3:
	addi.d	$a2, $a2, -24
	b	.Lreturn
	_asm_extable .Lld_3, .Lfix_3
	_asm_extable .Lst_3, .Lfix_3
.Lfix_4:
	addi.d	$a2, $a2, -32
	b	.Lreturn
	_asm_extable .Lld_4, .Lfix_4
	_asm_extable .Lst_4, .Lfix_4
.Lfix_5:
	addi.d	$a2, $a2, -40
	b	.Lreturn
	_asm_extable .Lld_5, .Lfix_5
	_asm_extable .Lst_5, .Lfix_5
.Lfix_6:
	addi.d	$a2, $a2, -48
	b	.Lreturn
	_asm_extable .Lld_6, .Lfix_6
	_asm_extable .Lst_6, .Lfix_6
.Lfix_7:
	addi.d	$a2, $a2, -56
	b	.Lreturn
	_asm_extable .Lld_7, .Lfix_7
	_asm_extable .Lst_7, .Lfix_7
.Lfix_8:
	addi.d	$a2, $a2, -64
	b	.Lreturn
	_asm_extable .Lld_8, .Lfix_8
	_asm_extable .Lst_8, .Lfix_8
.Lfix_9:
	addi.d	$a2, $a2, -72
	b	.Lreturn
	_asm_extable .Lld_9, .Lfix_9
	_asm_extable .Lst_9, .Lfix_9
.Lfix_10:
	addi.d	$a2, $a2, -80
	b	.Lreturn
	_asm_extable .Lld_10, .Lfix_10
	_asm_extable .Lst_10, .Lfix_10
.Lfix_11:
	addi.d	$a2, $a2, -88
	b	.Lreturn
	_asm_extable .Lld_11, .Lfix_11
	_asm_extable .Lst_11, .Lfix_11
.Lfix_12:
	addi.d	$a2, $a2, -96
	b	.Lreturn
	_asm_extable .Lld_12, .Lfix_12
	_asm_extable .Lst_12, .Lfix_12
.Lfix_13:
	addi.d	$a2, $a2, -104
	b	.Lreturn
	_asm_extable .Lld_13, .Lfix_13
	_asm_extable .Lst_13, .Lfix_13
.Lfix_14:
	addi.d	$a2, $a2, -112
	b	.Lreturn
	_asm_extable .Lld_14, .Lfix_14
	_asm_extable .Lst_14, .Lfix_14
.Lfix_15:
	addi.d	$a2, $a2, -120
	b	.Lreturn
	_asm_extable .Lld_15, .Lfix_15
	_asm_extable .Lst_15, .Lfix_15
.Lfix_16:
	addi.d	$a2, $a2, -128
	b	.Lreturn
	_asm_extable .Lld_16, .Lfix_16
	_asm_extable .Lst_16, .Lfix_16
.Lfix_17:
	addi.d	$a2, $a2, -136
	b	.Lreturn
	_asm_extable .Lld_17, .Lfix_17
	_asm_extable .Lst_17, .Lfix_17
.Lfix_18:
	addi.d	$a2, $a2, -144
	b	.Lreturn
	_asm_extable .Lld_18, .Lfix_18
	_asm_extable .Lst_18, .Lfix_18
.Lfix_19:
	addi.d	$a2, $a2, -152
	b	.Lreturn
	_asm_extable .Lld_19, .Lfix_19
	_asm_extable .Lst_19, .Lfix_19
.Lfix_20:
	addi.d	$a2, $a2, -160
	b	.Lreturn
	_asm_extable .Lld_20, .Lfix_20
	_asm_extable .Lst_20, .Lfix_20
.Lfix_21:
	addi.d	$a2, $a2, -168
	b	.Lreturn
	_asm_extable .Lld_21, .Lfix_21
	_asm_extable .Lst_21, .Lfix_21
.Lfix_22:
	addi.d	$a2, $a2, -176
	b	.Lreturn
	_asm_extable .Lld_22, .Lfix_22
	_asm_extable .Lst_22, .Lfix_22
.Lfix_23:
	addi.d	$a2, $a2, -184
	b	.Lreturn
	_asm_extable .Lld_23, .Lfix_23
	_asm_extable .Lst_23, .Lfix_23
.Lfix_24:
	addi.d	$a2, $a2, -192
	b	.Lreturn
	_asm_extable .Lld_24, .Lfix_24
	_asm_extable .Lst_24, .Lfix_24
.Lfix_25:
	addi.d	$a2, $a2, -200
	b	.Lreturn
	_asm_extable .Lld_25, .Lfix_25
	_asm_extable .Lst_25, .Lfix_25
.Lfix_26:
	addi.d	$a2, $a2, -208
	b	.Lreturn
	_asm_extable .Lld_26, .Lfix_26
	_asm_extable .Lst_26, .Lfix_26
.Lfix_27:
	addi.d	$a2, $a2, -216
	b	.Lreturn
	_asm_extable .Lld_27, .Lfix_27
	_asm_extable .Lst_27, .Lfix_27
.Lfix_28:
	addi.d	$a2, $a2, -224
	b	.Lreturn
	_asm_extable .Lld_28, .Lfix_28
	_asm_extable .Lst_28, .Lfix_28
.Lfix_29:
	addi.d	$a2, $a2, -232
	b	.Lreturn
	_asm_extable .Lld_29, .Lfix_29
	_asm_extable .Lst_29, .Lfix_29
.Lfix_30:
	addi.d	$a2, $a2, -240
	b	.Lreturn
	_asm_extable .Lld_30, .Lfix_30
	_asm_extable .Lst_30, .Lfix_30
.Lfix_31:
	addi.d	$a2, $a2, -248
	b	.Lreturn
	_asm_extable .Lld_31, .Lfix_31
	_asm_extable .Lst_31, .Lfix_31
.Lfix_32:
	addi.d	$a2, $a2, -0
	b	.Lreturn
	_asm_extable .Lld_32, .Lfix_32
	_asm_extable .Lst_32, .Lfix_32
.Lfix_33:
	addi.d	$a2, $a2, -8
	b	.Lreturn
	_asm_extable .Lld_33, .Lfix_33
	_asm_extable .Lst_33, .Lfix_33
.Lfix_34:
	addi.d	$a2, $a2, -16
	b	.Lreturn
	_asm_extable .Lld_34, .Lfix_34
	_asm_extable .Lst_34, .Lfix_34
.Lfix_35:
	addi.d	$a2, $a2, -24
	b	.Lreturn
	_asm_extable .Lld_35, .Lfix_35
	_asm_extable .Lst_35, .Lfix_35
.Lfix_36:
	addi.d	$a2, $a2, -32
	b	.Lreturn
	_asm_extable .Lld_36, .Lfix_36
	_asm_extable .Lst_36, .Lfix_36
.Lfix_37:
	addi.d	$a2, $a2, -40
	b	.Lreturn
	_asm_extable .Lld_37, .Lfix_37
	_asm_extable .Lst_37, .Lfix_37
.Lfix_38:
	addi.d	$a2, $a2, -48
	b	.Lreturn
	_asm_extable .Lld_38, .Lfix_38
	_asm_extable .Lst_38, .Lfix_38
.Lfix_39:
	addi.d	$a2, $a2, -56
	b	.Lreturn
	_asm_extable .Lld_39, .Lfix_39
	_asm_extable .Lst_39, .Lfix_39
	_asm_extable .Lld_tail, .Lreturn
	_asm_extable .Lst_tail, .Lreturn
	_asm_extable .Lld_byte, .Lreturn
	_asm_extable .Lst_byte, .Lreturn
	_asm_extable .Lald_ld, .Lreturn
	_asm_extable .Lald_st, .Lreturn
	_asm_extable .Lsh_first_load, .Lreturn
	_asm_extable .Lsh_next_load, .Lreturn
	_asm_extable .Lsh_store, .Lreturn

/* LSX path fixups: restore saved vr0-vr3 and return remaining count. */
.Lvfix_0:
	addi.d	$a2, $a2, -0
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_0, .Lvfix_0
	_asm_extable .Lvst_0, .Lvfix_0
.Lvfix_1:
	addi.d	$a2, $a2, -16
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_1, .Lvfix_1
	_asm_extable .Lvst_1, .Lvfix_1
.Lvfix_2:
	addi.d	$a2, $a2, -32
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_2, .Lvfix_2
	_asm_extable .Lvst_2, .Lvfix_2
.Lvfix_3:
	addi.d	$a2, $a2, -48
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_3, .Lvfix_3
	_asm_extable .Lvst_3, .Lvfix_3
.Lvfix_4:
	addi.d	$a2, $a2, -64
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_4, .Lvfix_4
	_asm_extable .Lvst_4, .Lvfix_4
.Lvfix_5:
	addi.d	$a2, $a2, -80
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_5, .Lvfix_5
	_asm_extable .Lvst_5, .Lvfix_5
.Lvfix_6:
	addi.d	$a2, $a2, -96
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_6, .Lvfix_6
	_asm_extable .Lvst_6, .Lvfix_6
.Lvfix_7:
	addi.d	$a2, $a2, -112
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_7, .Lvfix_7
	_asm_extable .Lvst_7, .Lvfix_7
.Lvfix_8:
	addi.d	$a2, $a2, -128
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_8, .Lvfix_8
	_asm_extable .Lvst_8, .Lvfix_8
.Lvfix_9:
	addi.d	$a2, $a2, -144
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_9, .Lvfix_9
	_asm_extable .Lvst_9, .Lvfix_9
.Lvfix_10:
	addi.d	$a2, $a2, -160
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_10, .Lvfix_10
	_asm_extable .Lvst_10, .Lvfix_10
.Lvfix_11:
	addi.d	$a2, $a2, -176
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_11, .Lvfix_11
	_asm_extable .Lvst_11, .Lvfix_11
.Lvfix_12:
	addi.d	$a2, $a2, -192
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_12, .Lvfix_12
	_asm_extable .Lvst_12, .Lvfix_12
.Lvfix_13:
	addi.d	$a2, $a2, -208
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_13, .Lvfix_13
	_asm_extable .Lvst_13, .Lvfix_13
.Lvfix_14:
	addi.d	$a2, $a2, -224
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_14, .Lvfix_14
	_asm_extable .Lvst_14, .Lvfix_14
.Lvfix_15:
	addi.d	$a2, $a2, -240
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_15, .Lvfix_15
	_asm_extable .Lvst_15, .Lvfix_15
.Lvfix_16:
	addi.d	$a2, $a2, -256
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_16, .Lvfix_16
	_asm_extable .Lvst_16, .Lvfix_16
.Lvfix_17:
	addi.d	$a2, $a2, -272
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_17, .Lvfix_17
	_asm_extable .Lvst_17, .Lvfix_17
.Lvfix_18:
	addi.d	$a2, $a2, -288
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_18, .Lvfix_18
	_asm_extable .Lvst_18, .Lvfix_18
.Lvfix_19:
	addi.d	$a2, $a2, -304
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_19, .Lvfix_19
	_asm_extable .Lvst_19, .Lvfix_19
.Lvfix_20:
	addi.d	$a2, $a2, -320
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_20, .Lvfix_20
	_asm_extable .Lvst_20, .Lvfix_20
.Lvfix_21:
	addi.d	$a2, $a2, -336
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_21, .Lvfix_21
	_asm_extable .Lvst_21, .Lvfix_21
.Lvfix_22:
	addi.d	$a2, $a2, -352
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_22, .Lvfix_22
	_asm_extable .Lvst_22, .Lvfix_22
.Lvfix_23:
	addi.d	$a2, $a2, -368
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_23, .Lvfix_23
	_asm_extable .Lvst_23, .Lvfix_23
.Lvfix_24:
	addi.d	$a2, $a2, -384
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_24, .Lvfix_24
	_asm_extable .Lvst_24, .Lvfix_24
.Lvfix_25:
	addi.d	$a2, $a2, -400
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_25, .Lvfix_25
	_asm_extable .Lvst_25, .Lvfix_25
.Lvfix_26:
	addi.d	$a2, $a2, -416
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_26, .Lvfix_26
	_asm_extable .Lvst_26, .Lvfix_26
.Lvfix_27:
	addi.d	$a2, $a2, -432
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_27, .Lvfix_27
	_asm_extable .Lvst_27, .Lvfix_27
.Lvfix_28:
	addi.d	$a2, $a2, -448
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_28, .Lvfix_28
	_asm_extable .Lvst_28, .Lvfix_28
.Lvfix_29:
	addi.d	$a2, $a2, -464
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_29, .Lvfix_29
	_asm_extable .Lvst_29, .Lvfix_29
.Lvfix_30:
	addi.d	$a2, $a2, -480
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_30, .Lvfix_30
	_asm_extable .Lvst_30, .Lvfix_30
.Lvfix_31:
	addi.d	$a2, $a2, -496
	vld	$vr0, $sp, 0
	vld	$vr1, $sp, 16
	vld	$vr2, $sp, 32
	vld	$vr3, $sp, 48
	addi.d	$sp, $sp, 64
	b	.Lreturn
	_asm_extable .Lvld_31, .Lvfix_31
	_asm_extable .Lvst_31, .Lvfix_31

	_asm_extable .Luvec_peel_ld, .Lreturn
	_asm_extable .Luvec_peel_st, .Lreturn
	_asm_extable .Luvec_vld_0, .Luvec_fix0
	_asm_extable .Luvec_vld_1, .Luvec_fix0
	_asm_extable .Luvec_vld_2, .Luvec_fix16
	_asm_extable .Luvec_vld_3, .Luvec_fix32
	_asm_extable .Luvec_vld_4, .Luvec_fix48
	_asm_extable .Luvec_vld_5, .Luvec_fix64
	_asm_extable .Luvec_vst_0, .Luvec_fix0
	_asm_extable .Luvec_vst_1, .Luvec_fix16
	_asm_extable .Luvec_vst_2, .Luvec_fix32
	_asm_extable .Luvec_vst_3, .Luvec_fix48

.section .rodata
.balign 16
.Lvshuf_masks:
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
