//! Not a demo: the smallest world, for the tests of the bridge.

use labkit::Simulation;

/// Counters that grow by the amount they are given.
pub struct Counters(Vec<f32>);

impl Simulation for Counters {
    fn start(config: &[f32]) -> Self {
        Self(config.to_vec())
    }

    fn step(&mut self, input: &[f32]) {
        for value in &mut self.0 {
            *value += input[0];
        }
    }

    fn draw(&self) -> Vec<u8> {
        self.0.iter().map(|value| *value as u8).collect()
    }
}

labkit::simulation_demo!(Counters);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let mut world = Counters::start(&[1.0, 5.0]);
        world.step(&[2.0]);
        assert_eq!(world.draw(), [3, 7]);
    }
}
