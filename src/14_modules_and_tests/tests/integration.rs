//! Integration test: this file links the library as an EXTERNAL crate.
//! It can only use the public API — which is exactly the point: it keeps
//! the public surface honest.

use modules_and_tests_lib::geometry::{circle_area, Shape};
use modules_and_tests_lib::text::reverse_words;

#[test]
fn public_api_circle() {
    assert!((circle_area(2.0) - 4.0 * std::f64::consts::PI).abs() < 1e-9);
}

#[test]
fn public_api_text() {
    assert_eq!(reverse_words("a b c"), "c b a");
}

#[test]
fn public_api_shape_area() {
    let s = Shape::Rectangle {
        width: 1.0,
        height: 1.0,
    };
    assert_eq!(modules_and_tests_lib::geometry::shape_area(&s), 1.0);
}
