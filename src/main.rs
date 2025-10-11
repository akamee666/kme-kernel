#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

global_asm!(include_str!("boot.s"));

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn _start() {
    let vga_buffer = 0xb8000 as *mut u8;
    let mut offset = 160;
    let text = "Hello from kme-kernel!";

    unsafe {
        for byte in text.bytes() {
            *vga_buffer.add(offset) = byte;
            *vga_buffer.add(offset + 1) = 0x0f;
            offset += 2;
        }
    }
    loop {}
}
