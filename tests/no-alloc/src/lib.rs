//! A `no_std` staticlib with no global allocator that calls a counting function of the library.
//! It builds when the library needs no allocator, and fails to link with "no global memory
//! allocator found but one is required" when the library does.

#![no_std]

use ltr8_unicode_units::code_point_length;

/// The code points of `length` octets at `octets`.
///
/// # Safety
///
/// `octets` must be valid for reads of `length` octets.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count(octets: *const u8, length: usize) -> usize {
    // SAFETY: the caller promises the octets.
    code_point_length(unsafe { core::slice::from_raw_parts(octets, length) })
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
