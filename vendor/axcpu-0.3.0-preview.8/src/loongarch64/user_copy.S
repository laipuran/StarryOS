.section .text
.global user_copy
/*
 * size_t user_copy(void *dst, const void *src, size_t size)
 *
 * $a2 always holds the number of bytes not yet successfully copied from the
 * current copy position. It is decremented only after a store completes.
 * Every faulting load/store jumps to .Lreturn, which returns that exact
 * remaining count. Wide accesses are used only when both pointers are
 * 8-byte aligned and at least 8 bytes remain; aligned ld.d/st.d cannot cross
 * a page boundary. Each wide load is immediately followed by its store so
 * that a fault preserves the same copied prefix as the byte path.
 */
user_copy:
	beqz	$a2, .Lreturn

	or	$t8, $a0, $a1
	andi	$t8, $t8, 7
	bnez	$t8, .Lbyte_copy

	li.d	$t8, 64
	bltu	$a2, $t8, .Lword_tail

.Lword64:
.Lld_d0:
	ld.d	$t0, $a1, 0
.Lst_d0:
	st.d	$t0, $a0, 0
	addi.d	$a2, $a2, -8
.Lld_d1:
	ld.d	$t1, $a1, 8
.Lst_d1:
	st.d	$t1, $a0, 8
	addi.d	$a2, $a2, -8
.Lld_d2:
	ld.d	$t2, $a1, 16
.Lst_d2:
	st.d	$t2, $a0, 16
	addi.d	$a2, $a2, -8
.Lld_d3:
	ld.d	$t3, $a1, 24
.Lst_d3:
	st.d	$t3, $a0, 24
	addi.d	$a2, $a2, -8
.Lld_d4:
	ld.d	$t4, $a1, 32
.Lst_d4:
	st.d	$t4, $a0, 32
	addi.d	$a2, $a2, -8
.Lld_d5:
	ld.d	$t5, $a1, 40
.Lst_d5:
	st.d	$t5, $a0, 40
	addi.d	$a2, $a2, -8
.Lld_d6:
	ld.d	$t6, $a1, 48
.Lst_d6:
	st.d	$t6, $a0, 48
	addi.d	$a2, $a2, -8
.Lld_d7:
	ld.d	$t7, $a1, 56
.Lst_d7:
	st.d	$t7, $a0, 56
	addi.d	$a2, $a2, -8

	addi.d	$a0, $a0, 64
	addi.d	$a1, $a1, 64
	bgeu	$a2, $t8, .Lword64

.Lword_tail:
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

	_asm_extable .Lld_d0, .Lreturn
	_asm_extable .Lst_d0, .Lreturn
	_asm_extable .Lld_d1, .Lreturn
	_asm_extable .Lst_d1, .Lreturn
	_asm_extable .Lld_d2, .Lreturn
	_asm_extable .Lst_d2, .Lreturn
	_asm_extable .Lld_d3, .Lreturn
	_asm_extable .Lst_d3, .Lreturn
	_asm_extable .Lld_d4, .Lreturn
	_asm_extable .Lst_d4, .Lreturn
	_asm_extable .Lld_d5, .Lreturn
	_asm_extable .Lst_d5, .Lreturn
	_asm_extable .Lld_d6, .Lreturn
	_asm_extable .Lst_d6, .Lreturn
	_asm_extable .Lld_d7, .Lreturn
	_asm_extable .Lst_d7, .Lreturn
	_asm_extable .Lld_tail, .Lreturn
	_asm_extable .Lst_tail, .Lreturn
	_asm_extable .Lld_byte, .Lreturn
	_asm_extable .Lst_byte, .Lreturn
