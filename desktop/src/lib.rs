//! Combine Thesaurus for Windows and Linux. One file, no toolkit, no runtime.
//! The dictionary sits inside the program, so the system only loads the parts being read.
#![no_std]
extern crate alloc;
mod draw;
mod ui;
#[cfg(windows)]
mod win;
#[cfg(not(windows))]
mod x11;

static WORDS: &[u8] = include_bytes!("../../data/words.bin");

use core::alloc::{GlobalAlloc, Layout};
struct Heap;
#[global_allocator]
static HEAP: Heap = Heap;
#[cfg(windows)]
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { win::HeapAlloc(win::GetProcessHeap(), 0, l.size()) }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) { win::HeapFree(win::GetProcessHeap(), 0, p); }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 { win::HeapReAlloc(win::GetProcessHeap(), 0, p, n) }
}
#[cfg(not(windows))]
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { x11::malloc(l.size()) }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) { x11::free(p) }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 { x11::realloc(p, n) }
}
#[panic_handler]
fn panic(i: &core::panic::PanicInfo) -> ! {
    #[cfg(windows)]
    win::die(i);
    #[cfg(not(windows))]
    x11::die(i)
}
