#![no_std]
#![no_main]

use limine::BaseRevision;
use limine::request::{FramebufferRequest, RequestsEndMarker, RequestsStartMarker};

use core::arch::asm;

/// Sets the base revision to the latest revision supported by the crate.
/// See specification for further info.
/// Be sure to mark all limine requests with #[used], otherwise they may be removed by the compiler.
#[used]
// The .requests section allows limine to find the requests faster and more safely.
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

/// Define the stand and end markers for Limine requests.
#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();
#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

const PORT: u16 = 0x3f8;
const THR_EMPTY: u8 = 1 << 5;

#[unsafe(no_mangle)]
unsafe extern "C" fn kmain() -> ! {
    outb(PORT + 3, 1 << 7); // set DLAB to change baud rate
    outb(PORT + 0, 0x03); // lo byte
    outb(PORT + 1, 0x00); // hi byte
    outb(PORT + 3, 0x03); // clear bit and restore 8N1
    outb(PORT + 2, 0xC7); // enable fifo, clear it and transmiter.
    outb(PORT + 4, 0x1E); // enable loopback to test serial chip

    // testing serial chip by sending 0xFF
    outb(PORT + 0, 0xFF);
    assert_eq!(inb(PORT + 0), 0xFF);

    outb(PORT + 4, 0x03); // enable DTR (Data terminal ready), RTS (Request to send) and disable loopback.

    write_str_to_serial("\n\nHello world from serial!");
    // All limine requests must also be referenced in a called function, otherwise they may be
    // removed by the linker.
    assert!(BASE_REVISION.is_supported());
    loop {}
}

fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
        "out dx, al",
        in("dx") port,
        in("al") value,
        );
    }
}

fn inb(port: u16) -> u8 {
    let ret;
    unsafe {
        asm!(
        "in al, dx",
        in("dx") port,
        out("al") ret,
        );
    }
    ret
}

fn write_str_to_serial(string: &str) {
    for byte in string.as_bytes() {
        // wait until thr empty
        while is_empty() == true {}
        outb(PORT, *byte);
    }
}

fn write_byte_to_serial(byte: u8) {
    // wait until thr empty
    while is_empty() == true {}
    outb(PORT, byte);
}

fn read_serial() -> u8 {
    while inb(PORT + 5) & 1 == 0 {}
    return inb(PORT);
}

fn is_empty() -> bool {
    return inb(PORT + 5) & THR_EMPTY == 0;
}

#[panic_handler]
fn rust_panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
