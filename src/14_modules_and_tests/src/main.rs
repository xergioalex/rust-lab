//! 14_modules_and_tests — mod, pub, use, unit tests, doc tests.
//!
//! Run me:  cargo run --bin 14_modules_and_tests
//!
//! This lesson is unusual: the "module" is the library part of the
//! binary crate. See src/lib.rs in this same directory for the tested
//! code, and this main.rs for the demo driver.

use modules_and_tests_lib::geometry::{circle_area, Shape};
use modules_and_tests_lib::text::reverse_words;

fn main() {
    // --- Module visibility in one glance ----------------------------------------
    // lib.rs declares `pub mod geometry;` and `pub mod text;`.
    // Inside geometry.rs, `pub fn circle_area` is reachable from outside;
    // private items (no pub) are not. `use` brings names into scope.
    let r = 2.0;
    println!("circle area (r={r}): {:.4}", circle_area(r));

    // Enums from the library work like any local type.
    let shape = Shape::Rectangle {
        width: 3.0,
        height: 4.0,
    };
    println!("shape: {shape:?}");

    // --- Testing workflow -----------------------------------------------------------
    // The library carries #[cfg(test)] mod tests with unit tests, and
    // doc comments with ```rust blocks that are compiled as doc tests.
    //
    //   cargo test -p lesson14_modules_and_tests                # all tests
    //   cargo test -p lesson14_modules_and_tests -- --nocapture # show prints
    //
    println!("run the tests: cargo test -p lesson14_modules_and_tests");

    // --- A quick demonstration of what the tests cover ---------------------------------
    assert_eq!(reverse_words("hello world foo"), "foo world hello");
    println!("reverse_words sanity check passed (same assertion as the unit test)");

    // --- cargo test layout ----------------------------------------------------------------
    // Three test locations, same crate:
    //   1. #[cfg(test)] mod tests inside source files  -> unit tests
    //   2. tests/ directory at crate root               -> integration tests
    //   3. doc comments on pub items                    -> doc tests
    // Integration tests (tests/*.rs) link the crate as an external
    // consumer: they can only use the public API. That boundary is the
    // feature — it keeps the public surface honest.
    println!("see src/lib.rs and tests/integration.rs for the test layout");
}
