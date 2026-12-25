//! Two substances: one feeds, the other eats and multiplies. Spots appear.

use labkit::{Simulation, SplitMix64};

const WIDTH: usize = 360;
const HEIGHT: usize = 224;

pub struct Skin {
    /// How much there is of each substance, from 0 to 1, in every place.
    food: Vec<f32>,
    eater: Vec<f32>,
    next_food: Vec<f32>,
    next_eater: Vec<f32>,
    look: usize,
}

/// Dark, middle and light colors of each skin.
const LOOKS: [[[f32; 3]; 3]; 3] = [
    [
        [236.0, 178.0, 92.0],
        [150.0, 78.0, 28.0],
        [38.0, 20.0, 14.0],
    ],
    [
        [14.0, 30.0, 44.0],
        [20.0, 120.0, 130.0],
        [236.0, 244.0, 214.0],
    ],
    [
        [30.0, 12.0, 24.0],
        [196.0, 62.0, 30.0],
        [255.0, 224.0, 160.0],
    ],
];

impl Skin {
    fn touch(&mut self, x: f32, y: f32, radius: isize, amount: f32) {
        let (cx, cy) = ((x * WIDTH as f32) as isize, (y * HEIGHT as f32) as isize);
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * radius {
                    let x = (cx + dx).rem_euclid(WIDTH as isize) as usize;
                    let y = (cy + dy).rem_euclid(HEIGHT as isize) as usize;
                    self.eater[y * WIDTH + x] = amount;
                    self.food[y * WIDTH + x] = 1.0 - amount;
                }
            }
        }
    }

    fn react(&mut self, feed: f32, kill: f32) {
        // Whole rows: the compiler knows their size and stops checking it.
        let food = self.food.as_chunks::<WIDTH>().0;
        let eater = self.eater.as_chunks::<WIDTH>().0;
        let next_food = self.next_food.as_chunks_mut::<WIDTH>().0;
        let next_eater = self.next_eater.as_chunks_mut::<WIDTH>().0;
        for (y, (new_food, new_eater)) in next_food.iter_mut().zip(next_eater).enumerate() {
            let (up, down) = ((y + HEIGHT - 1) % HEIGHT, (y + 1) % HEIGHT);
            let foods = [&food[up], &food[y], &food[down]];
            let eaters = [&eater[up], &eater[y], &eater[down]];
            let mut place = |left: usize, x: usize, right: usize| {
                // What arrives from the neighbors, minus what leaves.
                let spread = |[up, middle, down]: [&[f32; WIDTH]; 3]| {
                    0.2 * (up[x] + down[x] + middle[left] + middle[right])
                        + 0.05 * (up[left] + up[right] + down[left] + down[right])
                        - middle[x]
                };
                let (a, b) = (foods[1][x], eaters[1][x]);
                let eaten = a * b * b;
                new_food[x] = a + spread(foods) - eaten + feed * (1.0 - a);
                new_eater[x] = b + 0.5 * spread(eaters) + eaten - (kill + feed) * b;
            };
            place(WIDTH - 1, 0, 1);
            (1..WIDTH - 1).for_each(|x| place(x - 1, x, x + 1));
            place(WIDTH - 2, WIDTH - 1, 0);
        }
        std::mem::swap(&mut self.food, &mut self.next_food);
        std::mem::swap(&mut self.eater, &mut self.next_eater);
    }
}

impl Simulation for Skin {
    /// [seed, look]
    fn start(config: &[f32]) -> Self {
        let size = WIDTH * HEIGHT;
        let mut skin = Skin {
            food: vec![1.0; size],
            eater: vec![0.0; size],
            next_food: vec![1.0; size],
            next_eater: vec![0.0; size],
            look: config
                .get(1)
                .map_or(0, |l| *l as usize)
                .min(LOOKS.len() - 1),
        };
        let mut dice = SplitMix64::new(config.first().map_or(1, |s| *s as u64));
        for _ in 0..26 {
            skin.touch(dice.next_f32(), dice.next_f32(), 3, 0.5);
        }
        skin
    }

    /// [feed, kill, times, painting, x, y], where painting is 1 or -1 to clean.
    fn step(&mut self, input: &[f32]) {
        let &[feed, kill, times, painting, x, y] = input else {
            return;
        };
        if painting != 0.0 {
            self.touch(
                x,
                y,
                if painting > 0.0 { 4 } else { 14 },
                painting.max(0.0) * 0.5,
            );
        }
        for _ in 0..(times as u32).min(40) {
            self.react(feed.clamp(0.0, 0.1), kill.clamp(0.0, 0.1));
        }
    }

    fn draw(&self) -> Vec<u8> {
        let [dark, middle, light] = LOOKS[self.look];
        let mut picture = vec![0; WIDTH * HEIGHT * 4];
        for (pixel, &eater) in picture.as_chunks_mut::<4>().0.iter_mut().zip(&self.eater) {
            let t = (eater * 3.2).clamp(0.0, 1.0);
            let (from, to, t) = if t < 0.5 {
                (dark, middle, t * 2.0)
            } else {
                (middle, light, t * 2.0 - 1.0)
            };
            let channel = |c: usize| (from[c] + (to[c] - from[c]) * t) as u8;
            *pixel = [channel(0), channel(1), channel(2), 255];
        }
        picture
    }
}

labkit::simulation_demo!(Skin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_first_touch_nothing_happens() {
        let mut skin = Skin::start(&[1.0, 0.0]);
        skin.food.fill(1.0);
        skin.eater.fill(0.0);
        skin.step(&[0.037, 0.06, 40.0, 0.0, 0.0, 0.0]);
        assert!(skin.eater.iter().all(|&b| b == 0.0) && skin.food.iter().all(|&a| a == 1.0));
    }

    #[test]
    fn a_few_drops_cover_the_skin() {
        let mut skin = Skin::start(&[1.0, 0.0]);
        let covered = |s: &Skin| s.eater.iter().filter(|&&b| b > 0.1).count();
        let before = covered(&skin);
        (0..50).for_each(|_| skin.step(&[0.037, 0.06, 40.0, 0.0, 0.0, 0.0]));
        assert!(covered(&skin) > before * 5);
        assert!(
            skin.eater
                .iter()
                .chain(&skin.food)
                .all(|v| (0.0..=1.0).contains(v))
        );
    }
}
