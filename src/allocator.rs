use core::alloc::{GlobalAlloc, Layout};

#[global_allocator]
pub static ALLOCATOR: KmeAllocator = KmeAllocator::new();

pub struct KmeAllocator {
    pub free: u8,
    pub used: u8,
}

impl KmeAllocator {
    pub fn new() -> KmeAllocator {
        KmeAllocator { free: 0, used: 0 }
    }
}

unsafe impl GlobalAlloc for KmeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // do it
        let zero = 0;
        zero as *mut u8
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // do it
    }
}
