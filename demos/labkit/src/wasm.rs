//! The border between a demo and the browser.
//!
//! WebAssembly functions only take and return numbers, so text crosses as a
//! position in memory and a length. This is the only `unsafe` code of the lab:
//! demos use the macros and stay safe.

use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};
use std::cell::RefCell;
use std::sync::Once;

thread_local! {
    static PANIC: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Keeps the message of a panic where the browser can read it after the crash.
pub fn remember_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            PANIC.with_borrow_mut(|message| *message = info.to_string());
        }));
    });
}

pub fn panic_message(length: bool) -> usize {
    PANIC.with_borrow(|message| {
        if length {
            message.len()
        } else {
            message.as_ptr() as usize
        }
    })
}

/// Every buffer starts at a multiple of 16, so it can hold numbers too.
fn layout(len: usize) -> Layout {
    Layout::from_size_align(len.max(1), 16).expect("the buffer is too large")
}

pub fn allocate(len: usize) -> *mut u8 {
    let layout = layout(len);
    let ptr = unsafe { alloc_zeroed(layout) };
    if ptr.is_null() {
        handle_alloc_error(layout);
    }
    ptr
}

/// # Safety
/// `ptr` and `len` must come from one call to [`allocate`].
pub unsafe fn release(ptr: *mut u8, len: usize) {
    unsafe { dealloc(ptr, layout(len)) };
}

/// # Safety
/// `ptr` must point to `len` initialized values that nobody changes meanwhile.
pub unsafe fn input<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        return &[];
    }
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// Copies what fits and returns the full length, so the caller can come back
/// with a larger buffer.
///
/// # Safety
/// `out` must point to `capacity` writable bytes.
pub unsafe fn output(bytes: &[u8], out: *mut u8, capacity: usize) -> usize {
    let fits = bytes.len().min(capacity);
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, fits) };
    bytes.len()
}

/// A world that advances in steps and can draw itself.
pub trait Simulation {
    fn start(config: &[f32]) -> Self;
    fn step(&mut self, input: &[f32]);
    fn draw(&self) -> Vec<u8>;
}

/// The exports every module has.
#[macro_export]
macro_rules! common_exports {
    () => {
        #[unsafe(no_mangle)]
        pub extern "C" fn lab_alloc(len: usize) -> *mut u8 {
            $crate::wasm::allocate(len)
        }

        /// # Safety
        /// `ptr` and `len` must come from one call to `lab_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn lab_free(ptr: *mut u8, len: usize) {
            unsafe { $crate::wasm::release(ptr, len) }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn lab_panic_ptr() -> usize {
            $crate::wasm::panic_message(false)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn lab_panic_len() -> usize {
            $crate::wasm::panic_message(true)
        }
    };
}

/// Exports `fn(&[u8]) -> impl AsRef<[u8]>` as a demo.
#[macro_export]
macro_rules! bytes_demo {
    ($run:expr) => {
        $crate::common_exports!();

        /// # Safety
        /// Both buffers must come from `lab_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn lab_run(
            ptr: *const u8,
            len: usize,
            out: *mut u8,
            capacity: usize,
        ) -> usize {
            $crate::wasm::remember_panics();
            let answer = $run(unsafe { $crate::wasm::input(ptr, len) });
            unsafe { $crate::wasm::output(answer.as_ref(), out, capacity) }
        }
    };
}

/// Exports `fn(&str) -> String` as a demo.
#[macro_export]
macro_rules! text_demo {
    ($run:expr) => {
        $crate::bytes_demo!(|bytes: &[u8]| $run(&String::from_utf8_lossy(bytes)));
    };
}

/// Exports a [`Simulation`] as a demo. The module keeps one world at a time.
#[macro_export]
macro_rules! simulation_demo {
    ($world:ty) => {
        $crate::common_exports!();

        thread_local! {
            static WORLD: std::cell::RefCell<Option<$world>> =
                const { std::cell::RefCell::new(None) };
        }

        /// # Safety
        /// `ptr` must point to `len` numbers in a buffer from `lab_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn lab_start(ptr: *const f32, len: usize) {
            $crate::wasm::remember_panics();
            let config = unsafe { $crate::wasm::input(ptr, len) };
            WORLD.set(Some(<$world as $crate::Simulation>::start(config)));
        }

        /// # Safety
        /// `ptr` must point to `len` numbers in a buffer from `lab_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn lab_step(ptr: *const f32, len: usize) {
            let input = unsafe { $crate::wasm::input(ptr, len) };
            WORLD.with_borrow_mut(|world| {
                let world = world.as_mut().expect("lab_start comes first");
                $crate::Simulation::step(world, input);
            });
        }

        /// # Safety
        /// `out` must point to `capacity` bytes in a buffer from `lab_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn lab_draw(out: *mut u8, capacity: usize) -> usize {
            WORLD.with_borrow(|world| {
                let world = world.as_ref().expect("lab_start comes first");
                let picture = $crate::Simulation::draw(world);
                unsafe { $crate::wasm::output(&picture, out, capacity) }
            })
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffers_are_aligned_even_when_empty() {
        for len in [0, 1, 17, 4096] {
            let ptr = allocate(len);
            assert_eq!(ptr as usize % 16, 0);
            unsafe { release(ptr, len) };
        }
    }

    #[test]
    fn output_reports_the_full_length() {
        let mut small = [0u8; 2];
        let needed = unsafe { output(b"rust", small.as_mut_ptr(), small.len()) };
        assert_eq!((needed, &small), (4, b"ru"));
    }
}
