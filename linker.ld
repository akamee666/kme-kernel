/* if i understood correctly, if i don't set this, the entrypoint of my program will be the beginning of .text section. So i guess i need this to make sure my entrypoint is correctly, i would then call */
ENTRY(_start)

SECTIONS {
  /* i think we can't start at 0x00000 because it's already occupied by grub. */
  . = 2M;

  .text : ALIGN(4K) { 
    *(.multiboot_header)
    *(.text)
  }

  /* Read-only data. */
  .rodata : ALIGN(4K) {
    *(.rodata)
  }

  /* Read-write data (initialized) */
  .data : ALIGN(4K)  {
    *(.data)
  }

  /* Read-write data (uninitialized) and stack */
  .bss : ALIGN(4K)  {
    *(COMMON)
    *(.bss)
  }
}
