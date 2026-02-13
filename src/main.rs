#![no_std]
#![no_main]

use crate::serial::SerialPort;
use core::fmt::Write;
use limine::BaseRevision;
use limine::memory_map::EntryType;
use limine::request::{
    FramebufferRequest, MemoryMapRequest, RequestsEndMarker, RequestsStartMarker,
};

extern crate alloc;
use alloc::vec;

mod allocator;
mod macros;
mod serial;

/// Sets the base revision to the latest revision supported by the crate.
/// See specification for further info.
/// Be sure to mark all limine requests with #[used], otherwise they may be removed by the compiler.
/// The .requests section allows limine to find the requests faster and more safely.
#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();
#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();
#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();
#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

#[used]
#[unsafe(link_section = ".requests")]
static MMAP: MemoryMapRequest = MemoryMapRequest::new();

#[unsafe(no_mangle)]
unsafe extern "C" fn kmain() -> ! {
    let mut serial = SerialPort::new();
    println!("Serial Port initialized!");
    let mmap_response = MMAP.get_response().unwrap();
    let mmap_entries = mmap_response.entries();
    for entry in mmap_entries {
        if entry.entry_type == EntryType::USABLE {
            print!("Memory Base: {} | ", entry.base);
            println!("Memory Length: {} KB", entry.length / 1024);
        }
    }

    // All limine requests must also be referenced in a called function, otherwise they may be
    // removed by the linker.
    assert!(BASE_REVISION.is_supported());
    loop {}
}

#[panic_handler]
fn rust_panic(info: &core::panic::PanicInfo) -> ! {
    println!("We panicked!! omg!!! here take this info: {}", info);
    loop {}
}
