# resources/multiboot2_docs.html
.section .multiboot_header
header_start:
  .align 8
  .long 0xE85250D6 # magic number
  .long 0x0 # arch
  .long header_end - header_start # length
  .long -(0xE85250D6 + 0 + (header_end - header_start)) # checksum

  .align 8
  .word 0 # type
  .word 0 # flags
  .long 8 # size
header_end:

.section .bss
.align 16
stack_bottom:
    .skip 65536
stack_top:

.section .text
.global _start
_start:
    mov esp, offset stack_top
    call kernel_main
