//! A spring for the hand: position, speed and three numbers.

use labkit::Simulation;

const POINTS: usize = 12;
/// The physics runs in small steps, whatever the screen does.
const STEP: f32 = 1.0 / 480.0;

#[derive(Clone, Copy)]
struct Body {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

/// Each ball follows the one before it. The first follows the hand.
pub struct Chain {
    balls: Vec<Body>,
    /// Time that did not complete a step.
    rest: f32,
}

impl Simulation for Chain {
    /// [balls, x, y]
    fn start(config: &[f32]) -> Self {
        let &[count, x, y] = config else {
            panic!("the chain needs three numbers")
        };
        let ball = Body {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
        };
        Chain {
            balls: vec![ball; (count as usize).clamp(1, POINTS)],
            rest: 0.0,
        }
    }

    /// [seconds, target x, target y, stiffness, damping, mass]
    fn step(&mut self, input: &[f32]) {
        let &[seconds, x, y, stiffness, damping, mass] = input else {
            return;
        };
        // After a long pause the world does not try to recover all the time.
        self.rest += seconds.clamp(0.0, 0.1);
        let mass = mass.max(0.1);
        while self.rest >= STEP {
            self.rest -= STEP;
            let mut target = (x, y);
            for ball in &mut self.balls {
                ball.vx += ((target.0 - ball.x) * stiffness - ball.vx * damping) / mass * STEP;
                ball.vy += ((target.1 - ball.y) * stiffness - ball.vy * damping) / mass * STEP;
                ball.x += ball.vx * STEP;
                ball.y += ball.vy * STEP;
                target = (ball.x, ball.y);
            }
        }
    }

    /// The position and the speed of each ball, as 32-bit numbers.
    fn draw(&self) -> Vec<u8> {
        let numbers = self.balls.iter().flat_map(|b| [b.x, b.y, b.vx, b.vy]);
        numbers.flat_map(f32::to_le_bytes).collect()
    }
}

labkit::simulation_demo!(Chain);

#[cfg(test)]
mod tests {
    use super::*;

    /// Lets go at 0 with the target at 1 and gives the largest x and the last.
    fn release(damping: f32, frame: f32) -> (f32, f32) {
        let mut chain = Chain::start(&[1.0, 0.0, 0.0]);
        let mut largest = 0f32;
        for _ in 0..(4.0 / frame) as usize {
            chain.step(&[frame, 1.0, 0.0, 200.0, damping, 1.0]);
            largest = largest.max(chain.balls[0].x);
        }
        (largest, chain.balls[0].x)
    }

    #[test]
    fn little_damping_bounces_and_enough_does_not() {
        let critical = 2.0 * 200f32.sqrt();
        assert!(release(6.0, 1.0 / 60.0).0 > 1.3);
        assert!(release(critical, 1.0 / 60.0).0 < 1.001);
        assert!((release(6.0, 1.0 / 60.0).1 - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_fast_screen_and_a_slow_one_feel_the_same() {
        let (fast, slow) = (release(10.0, 1.0 / 120.0), release(10.0, 1.0 / 30.0));
        assert!((fast.0 - slow.0).abs() < 0.02, "{fast:?} {slow:?}");
    }
}
