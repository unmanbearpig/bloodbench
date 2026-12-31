# Replay the two register-matched versions of the Rust block on a ring
# of 128 independent headers. EARLY selects the two earlier length writes.
.intel_syntax noprefix
.bss
.balign 64
headers:
    .skip 128 * 128
.text
.global _start
_start:
    sub rsp, 32
    mov byte ptr [rsp+0x18], 0
    lea r9, [rip+headers]
    lea r10, [r9+128*128]
    mov r14, r9
    mov r8d, 131072
    jmp next
    .balign 64
    .fill 39, 1, 0x90
next:
.if EARLY
    mov QWORD PTR [r14+0x40], 0
    mov QWORD PTR [r14+0x58], 0
.else
    # Same cache line, in the padding beyond the 96-byte header.
    mov QWORD PTR [r14+0x60], 0
    mov QWORD PTR [r14+0x68], 0
.endif
# Same alignment and machine code as the corresponding block in bgrep.
swap:
    vmovups ymm0, [r14+0x30]
    vmovups xmm1, [r14+0x10]
    vmovups xmm2, [r14+0x20]
    cmp QWORD PTR [r14+0x40], 0
.if REVERSE
    vmovups ymm3, [r14+0x40]
    vmovups [r14+0x40], xmm1
.else
    vmovups [r14+0x40], xmm1
    vmovups ymm3, [r14+0x40]
.endif
    vperm2f128 ymm1, ymm3, [r14], 0x21
    vmovups [r14], ymm0
    vmovups [r14+0x20], ymm1
    vmovups [r14+0x50], xmm2
    sete al
    test BYTE PTR [rsp+0x18], al
    jne unexpected
after:
    add r14, 128
    cmp r14, r10
    jne next
    mov r14, r9
    dec r8
    jne next
    xor edi, edi
    mov eax, 60
    syscall
    .org after+0x37, 0x90
unexpected:
    ud2
.section .note.GNU-stack,"",@progbits
