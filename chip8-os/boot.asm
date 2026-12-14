section .multiboot_header
align 8
header_start:
    dd 0xe85250d6                ; магия Multiboot2
    dd 0                         ; архитектура 0 (32-bit i386)
    dd header_end - header_start ; длина заголовка
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)) ; контрольная сумма

    ; закрывающий тег
    dw 0
    dw 0
    dd 8
header_end:

section .text
global _start
extern rust_main

_start:
    mov esp, stack_top ; настраиваем указатель стека
    call rust_main     ; прыгаем в Rust
    cli
.hang:
    hlt
    jmp .hang

section .bss
align 16
stack_bottom:
    resb 16384 ; 16 КБ стека
stack_top: