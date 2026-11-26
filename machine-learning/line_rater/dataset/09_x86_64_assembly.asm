section .data
    seed_val dq 0x5A5A5A5A12345678
    mask_val dq 0x00FF00FF00FF00FF
section .text
    global mix_buffer
; Standard stack frame prologue
    mov rbp, rsp
    test rsi, rsi
    jz .done
    xor rcx, rcx
; TODO: clobbering rcx without saving it will summon demons in caller
; SIB scale*8 strides 64-bit words; cmovz avoids branch misprediction on zero
    mov rax, [rdi + rcx*8]
    rol rax, 13
    xor rax, [rel seed_val]
    and rax, [rel mask_val]
    cmovz rax, [rel seed_val]
    mov [rdi + rcx*8], rax
    cmp rcx, rsi
    jb .loop
