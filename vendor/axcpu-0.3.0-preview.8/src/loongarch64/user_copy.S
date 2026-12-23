.section .text
.global user_copy
/*
 * size_t user_copy(void *dst, const void *src, size_t size)
 *
 * $a2 always holds the number of bytes not yet successfully copied from the
 * current copy position. Wide accesses are used only when both pointers are
 * 8-byte aligned and at least 8 bytes remain; aligned ld.d/st.d cannot cross
 * a page boundary. The 64-byte block alternates load/store pairs and
 * subtracts 64 from $a2 only after the whole block commits. Each pair's
 * fault fixup subtracts its already-committed prefix (0..56 bytes) before
 * returning, preserving the byte path's copied prefix and remaining count.
 */

.macro _user_copy_wide_pair idx, reg, offset
.Lld_\idx:
	ld.d	\reg, $a1, \offset
.Lst_\idx:
	st.d	\reg, $a0, \offset
.endm

.macro _user_copy_wide_fixup idx, done
.Lfix_\idx:
	addi.d	$a2, $a2, -\done
	b	.Lreturn
	_asm_extable .Lld_\idx, .Lfix_\idx
	_asm_extable .Lst_\idx, .Lfix_\idx
.endm

user_copy:
	beqz	$a2, .Lreturn

	or	$t8, $a0, $a1
	andi	$t8, $t8, 7
	bnez	$t8, .Lbyte_copy

	li.d	$t8, 64
	bltu	$a2, $t8, .Lword_tail

.Lword64:
	_user_copy_wide_pair 0, $t0, 0
	_user_copy_wide_pair 1, $t1, 8
	_user_copy_wide_pair 2, $t2, 16
	_user_copy_wide_pair 3, $t3, 24
	_user_copy_wide_pair 4, $t4, 32
	_user_copy_wide_pair 5, $t5, 40
	_user_copy_wide_pair 6, $t6, 48
	_user_copy_wide_pair 7, $t7, 56

	addi.d	$a2, $a2, -64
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

	_user_copy_wide_fixup 0, 0
	_user_copy_wide_fixup 1, 8
	_user_copy_wide_fixup 2, 16
	_user_copy_wide_fixup 3, 24
	_user_copy_wide_fixup 4, 32
	_user_copy_wide_fixup 5, 40
	_user_copy_wide_fixup 6, 48
	_user_copy_wide_fixup 7, 56

	_asm_extable .Lld_tail, .Lreturn
	_asm_extable .Lst_tail, .Lreturn
	_asm_extable .Lld_byte, .Lreturn
	_asm_extable .Lst_byte, .Lreturn
