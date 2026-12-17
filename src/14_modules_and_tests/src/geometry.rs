//! geometry module: public API of the lesson-14 library.

#![allow(dead_code)]
/// A shape enum: variants carry data differently on purpose.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
}

/// Public function: part of the crate's contract.
pub fn circle_area(radius: f64) -> f64 {
    assert!(radius >= 0.0, "radius must be positive");
    std::f64::consts::PI * radius * radius
}

/// Public function over the enum: pattern matching drives the logic.
pub fn shape_area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => circle_area(*r),
        Shape::Rectangle { width, height } => width * height,
    }
}

/// PRIVATE helper: not reachable outside this module tree.
fn squared(x: f64) -> f64 {
    x * x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squared_helper_works() {
        // Unit tests inside the module can see private items.
        assert_eq!(squared(3.0), 9.0);
    }
}
