//! The same work with the types known in advance, and with types found out
//! while the program runs.

use labkit::SplitMix64;

pub trait Shape {
    fn area(&self) -> u64;
}

pub struct Square(u64);
pub struct Rectangle(u64, u64);

impl Shape for Square {
    fn area(&self) -> u64 {
        self.0 * self.0
    }
}

impl Shape for Rectangle {
    fn area(&self) -> u64 {
        self.0 * self.1
    }
}

/// Static: the compiler makes one copy of this function for each shape.
pub fn total<S: Shape>(shapes: &[S]) -> u64 {
    shapes.iter().map(S::area).sum()
}

/// Dynamic: one copy for all. Each shape carries a pointer to its functions.
pub fn total_dyn(shapes: &[Box<dyn Shape>]) -> u64 {
    shapes.iter().map(|shape| shape.area()).sum()
}

const SHAPES: usize = 1000;

/// Takes "static 5000" or "dynamic 5000": the way, and how many rounds.
pub fn run(input: &str) -> String {
    let (way, rounds) = input.split_once(' ').unwrap_or((input, "1"));
    let rounds = rounds.parse::<u32>().unwrap_or(1).min(200_000);
    let mut random = SplitMix64::new(7);
    let mut side = || u64::from(random.below(9)) + 1;
    let (mut squares, mut rectangles) = (Vec::new(), Vec::new());
    let mut mixed: Vec<Box<dyn Shape>> = Vec::new();
    for i in 0..SHAPES {
        let (a, b) = (side(), side());
        match (way, i % 2) {
            ("static", 0) => squares.push(Square(a)),
            ("static", _) => rectangles.push(Rectangle(a, b)),
            (_, 0) => mixed.push(Box::new(Square(a))),
            _ => mixed.push(Box::new(Rectangle(a, b))),
        }
    }

    let mut sum = 0u64;
    for _ in 0..rounds {
        // `black_box` stops the compiler from doing the work only once.
        sum += if way == "static" {
            total(std::hint::black_box(&squares)) + total(std::hint::black_box(&rectangles))
        } else {
            total_dyn(std::hint::black_box(&mixed))
        };
    }
    sum.to_string()
}

labkit::text_demo!(run);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_give_the_same_total() {
        assert_eq!(run("static 3"), run("dynamic 3"));
        assert_ne!(run("static 1"), "0");
    }

    #[test]
    fn a_dyn_pointer_is_two_pointers_wide() {
        assert_eq!(size_of::<&dyn Shape>(), 2 * size_of::<&Square>());
    }
}
