	.section	__TEXT,__text,regular,pure_instructions
	.globl	__astrac_start                  ## -- Begin function _astrac_start
	.p2align	4
__astrac_start:                         ## @_astrac_start
	.cfi_startproc
## %bb.0:                               ## %entry
	pushq	%rax
	.cfi_def_cfa_offset 16
	leaq	l_str.0(%rip), %rdi
	callq	_printf
	popq	%rax
	retq
	.cfi_endproc
                                        ## -- End function
	.globl	_main                           ## -- Begin function main
	.p2align	4
_main:                                  ## @main
	.cfi_startproc
## %bb.0:                               ## %entry
	pushq	%rax
	.cfi_def_cfa_offset 16
	callq	__astrac_start
	xorl	%eax, %eax
	popq	%rcx
	retq
	.cfi_endproc
                                        ## -- End function
	.section	__TEXT,__const
	.p2align	4, 0x0                          ## @str.0
l_str.0:
	.asciz	"Hello, AstraLang!"

.subsections_via_symbols
