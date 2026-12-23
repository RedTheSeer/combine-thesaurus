//! Combine thesaurus: two words in, a map of words out. No network, no standard library on Android.
#![cfg_attr(any(target_os = "android", feature = "bare"), no_std)]
extern crate alloc;
pub mod blend;
pub mod db;
#[cfg(any(target_os = "android", feature = "jni"))]
pub mod jni;
pub mod meaning;
pub mod mine;
pub mod pair;
pub mod sound;
pub mod spell;

#[cfg(target_os = "android")]
mod phone {
    //! The three things a no_std library has to bring for itself: memory, and a way to die.
    use core::alloc::{GlobalAlloc, Layout};
    #[link(name = "c")]
    extern "C" {
        fn memalign(align: usize, size: usize) -> *mut u8;
        fn free(p: *mut u8);
        fn abort() -> !;
    }
    struct Bionic;
    unsafe impl GlobalAlloc for Bionic {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 { memalign(l.align().max(16), l.size()) }
        unsafe fn dealloc(&self, p: *mut u8, _: Layout) { free(p) }
    }
    #[global_allocator]
    static A: Bionic = Bionic;
    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! { unsafe { abort() } }
}
