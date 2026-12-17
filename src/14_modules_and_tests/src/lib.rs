//! Library surface for lesson 14: modules, visibility, tests.
//!
//! This lib.rs is the library crate root of the `lesson14_modules_and_tests`
//! package; other crates import it as `modules_and_tests_lib` (the `[lib] name`
//! in Cargo.toml). The binary (src/main.rs) consumes it exactly as an external
//! crate would.

pub mod geometry;
pub mod text;

/// Re-export at the crate root for convenience (the `pub use` pattern
/// libraries use to flatten their surface).
pub use geometry::Shape;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_area_is_positive() {
        assert!(geometry::circle_area(1.0) > 0.0);
    }

    #[test]
    fn reverse_words_round_trip() {
        let s = "one two three";
        assert_eq!(text::reverse_words(&text::reverse_words(s)), s);
    }

    #[test]
    #[should_panic(expected = "radius must be positive")]
    fn negative_radius_panics() {
        geometry::circle_area(-1.0);
    }

    #[test]
    fn shape_area_matches_expectations() {
        let rect = Shape::Rectangle {
            width: 2.0,
            height: 3.0,
        };
        let circle = Shape::Circle(1.0);
        assert!((geometry::shape_area(&rect) - 6.0).abs() < 1e-9);
        assert!((geometry::shape_area(&circle) - std::f64::consts::PI).abs() < 1e-9);
    }
}
