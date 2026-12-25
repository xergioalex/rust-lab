//! The random numbers of this demo, which are not random.
//!
//! Ruff only uses them to write compressed files, and here it never does. With
//! fixed numbers the module does not have to ask the browser for anything.

use getrandom::Error;

/// # Safety
/// `getrandom` calls it with a buffer of `len` bytes that it can write.
#[unsafe(no_mangle)]
unsafe extern "Rust" fn __getrandom_v03_custom(buffer: *mut u8, len: usize) -> Result<(), Error> {
    unsafe { buffer.write_bytes(0x5A, len) };
    Ok(())
}
