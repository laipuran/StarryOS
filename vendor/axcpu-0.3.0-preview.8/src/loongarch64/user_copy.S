.section .text
.global user_copy
/*
 * size_t user_copy(void *dst, const void *src, size_t size)
 *
 * $a2 always holds the number of bytes not yet successfully copied from the
 * current copy position. Wide accesses are used only when both pointers are
 * 8-byte aligned; aligned ld.d/st.d cannot cross a page boundary. The
 * 256-byte main loop unrolls four 64-byte blocks and only subtracts each
 * block size after all its stores commit. Each pair's fault fixup subtracts
 * its already-committed prefix (0..248 bytes) before returning, preserving
 * the byte path's copied prefix and remaining count.
 */
user_copy:
	beqz	$a2, .Lreturn

	or	$t8, $a0, $a1
	andi	$t8, $t8, 7
	bnez	$t8, .Lbyte_copy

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
	addi.d	$a2, $a2, -256
	b	.Lreturn
	_asm_extable .Lld_32, .Lfix_32
	_asm_extable .Lst_32, .Lfix_32
.Lfix_33:
	addi.d	$a2, $a2, -264
	b	.Lreturn
	_asm_extable .Lld_33, .Lfix_33
	_asm_extable .Lst_33, .Lfix_33
.Lfix_34:
	addi.d	$a2, $a2, -272
	b	.Lreturn
	_asm_extable .Lld_34, .Lfix_34
	_asm_extable .Lst_34, .Lfix_34
.Lfix_35:
	addi.d	$a2, $a2, -280
	b	.Lreturn
	_asm_extable .Lld_35, .Lfix_35
	_asm_extable .Lst_35, .Lfix_35
.Lfix_36:
	addi.d	$a2, $a2, -288
	b	.Lreturn
	_asm_extable .Lld_36, .Lfix_36
	_asm_extable .Lst_36, .Lfix_36
.Lfix_37:
	addi.d	$a2, $a2, -296
	b	.Lreturn
	_asm_extable .Lld_37, .Lfix_37
	_asm_extable .Lst_37, .Lfix_37
.Lfix_38:
	addi.d	$a2, $a2, -304
	b	.Lreturn
	_asm_extable .Lld_38, .Lfix_38
	_asm_extable .Lst_38, .Lfix_38
.Lfix_39:
	addi.d	$a2, $a2, -312
	b	.Lreturn
	_asm_extable .Lld_39, .Lfix_39
	_asm_extable .Lst_39, .Lfix_39
	_asm_extable .Lld_tail, .Lreturn
	_asm_extable .Lst_tail, .Lreturn
	_asm_extable .Lld_byte, .Lreturn
	_asm_extable .Lst_byte, .Lreturn
