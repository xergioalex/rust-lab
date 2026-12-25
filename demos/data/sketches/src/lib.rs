//! Counts different visitors in two ways: remembering all of them, and
//! remembering almost nothing.

use labkit::SplitMix64;
use serde::Serialize;
use std::collections::HashSet;

/// HyperLogLog. Each visitor becomes a random-looking number. A number that
/// starts with ten zeros appears once in a thousand, so if you have seen one,
/// about a thousand different visitors have passed. Many small drawers make
/// the guess steady.
struct Sketch {
    bits: u32,
    drawers: Vec<u8>,
}

impl Sketch {
    fn new(bits: u32) -> Self {
        Sketch {
            bits,
            drawers: vec![0; 1 << bits],
        }
    }

    fn add(&mut self, visitor: u64) {
        let hash = SplitMix64::new(visitor).next_u64();
        let drawer = (hash >> (64 - self.bits)) as usize;
        let zeros = (hash << self.bits).leading_zeros().min(64 - self.bits) as u8 + 1;
        self.drawers[drawer] = self.drawers[drawer].max(zeros);
    }

    fn estimate(&self) -> f64 {
        let m = self.drawers.len() as f64;
        let alpha = match self.drawers.len() {
            16 => 0.673,
            32 => 0.697,
            64 => 0.709,
            _ => 0.7213 / (1.0 + 1.079 / m),
        };
        let sum: f64 = self
            .drawers
            .iter()
            .map(|&zeros| 2f64.powi(-i32::from(zeros)))
            .sum();
        let raw = alpha * m * m / sum;
        // With few visitors, counting the empty drawers is more exact.
        let empty = self.drawers.iter().filter(|&&zeros| zeros == 0).count();
        if raw <= 2.5 * m && empty > 0 {
            m * (m / empty as f64).ln()
        } else {
            raw
        }
    }
}

#[derive(Serialize)]
struct Report {
    exact: usize,
    estimate: f64,
    /// Bytes of the numbers alone. The table that holds them takes more.
    exact_bytes: usize,
    sketch_bytes: usize,
    drawers: Vec<u8>,
}

/// Takes "visits people bits seed".
pub fn count(input: &str) -> String {
    let numbers: Vec<u64> = input.split(' ').flat_map(str::parse).collect();
    let [visits, people, bits, seed] = numbers[..] else {
        return "I need four numbers".to_string();
    };
    let mut dice = SplitMix64::new(seed);
    let mut sketch = Sketch::new(bits.clamp(4, 14) as u32);
    let mut everyone = HashSet::new();
    for _ in 0..visits.min(2_000_000) {
        // Not a small number: an identity, different for each seed.
        let visitor = (dice.next_u64() % people.max(1)) ^ (seed << 40);
        sketch.add(visitor);
        everyone.insert(visitor);
    }
    let report = Report {
        exact: everyone.len(),
        estimate: sketch.estimate(),
        exact_bytes: everyone.len() * size_of::<u64>(),
        sketch_bytes: sketch.drawers.len(),
        drawers: sketch.drawers,
    };
    serde_json::to_string(&report).expect("valid JSON")
}

labkit::text_demo!(count);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mistake_is_as_small_as_promised() {
        // The theory says 1.04 / sqrt(drawers). Look at the average of many.
        let (bits, people) = (10, 50_000u64);
        let runs = 60;
        let sum: f64 = (0..runs)
            .map(|run| {
                let mut sketch = Sketch::new(bits);
                (0..people).for_each(|i| sketch.add(i + run * 1_000_000));
                (sketch.estimate() / people as f64 - 1.0).powi(2)
            })
            .sum();
        let typical = (sum / runs as f64).sqrt();
        assert!((0.024..0.042).contains(&typical), "{typical}");
    }

    #[test]
    fn seeing_someone_twice_changes_nothing() {
        let mut sketch = Sketch::new(8);
        (0..100).for_each(|i| sketch.add(i));
        let before = sketch.drawers.clone();
        (0..100).for_each(|i| sketch.add(i));
        assert_eq!(before, sketch.drawers);
    }
}
