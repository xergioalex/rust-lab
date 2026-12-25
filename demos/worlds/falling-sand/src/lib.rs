//! A small world of grains. Each one only looks at its neighbors.

use labkit::{Simulation, SplitMix64};

const WIDTH: usize = 320;
const HEIGHT: usize = 200;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Grain {
    Air,
    Sand,
    Water,
    Wood,
    /// How long it will still burn.
    Fire(u8),
    Smoke(u8),
    Plant,
}

use Grain::*;

impl Grain {
    fn from_number(number: f32) -> Grain {
        match number as u8 {
            1 => Sand,
            2 => Water,
            3 => Wood,
            4 => Fire(40),
            5 => Plant,
            _ => Air,
        }
    }

    /// The sand sinks in water, and everything falls through air and smoke.
    fn falls_through(self, other: Grain) -> bool {
        match self {
            Sand => matches!(other, Air | Water | Smoke(_)),
            Water => matches!(other, Air | Smoke(_)),
            _ => false,
        }
    }

    /// How easily it catches fire, out of 256.
    fn burns(self) -> u32 {
        match self {
            Wood => 7,
            Plant => 48,
            _ => 0,
        }
    }
}

pub struct World {
    grains: Vec<Grain>,
    moved: Vec<bool>,
    dice: SplitMix64,
    time: u32,
}

impl World {
    fn at(&self, x: isize, y: isize) -> Option<Grain> {
        let inside = (0..WIDTH as isize).contains(&x) && (0..HEIGHT as isize).contains(&y);
        inside.then(|| self.grains[y as usize * WIDTH + x as usize])
    }

    fn put(&mut self, x: isize, y: isize, grain: Grain) {
        if self.at(x, y).is_some() {
            self.grains[y as usize * WIDTH + x as usize] = grain;
            self.moved[y as usize * WIDTH + x as usize] = true;
        }
    }

    fn disk(&mut self, x: isize, y: isize, radius: isize, grain: Grain) {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let there = self.at(x + dx, y + dy);
                // Liquids and grains do not erase what is already there.
                let free = match grain {
                    // What already burns goes on by itself.
                    Fire(_) => !matches!(there, Some(Fire(_))),
                    Air | Wood => true,
                    _ => there == Some(Air),
                };
                let loose = !matches!(grain, Sand | Water) || self.dice.below(3) == 0;
                if dx * dx + dy * dy <= radius * radius && free && loose {
                    self.put(x + dx, y + dy, grain);
                }
            }
        }
    }

    fn live(&mut self, x: isize, y: isize) {
        let grain = self.grains[y as usize * WIDTH + x as usize];
        let side = if self.dice.below(2) == 0 { 1 } else { -1 };
        let around = [(0, 1), (0, -1), (1, 0), (-1, 0)];
        match grain {
            Air | Wood => {}
            Sand | Water => {
                let mut ways = vec![(0, 1), (side, 1), (-side, 1)];
                if grain == Water {
                    ways.extend([(side, 0), (-side, 0)]);
                }
                let free = ways.into_iter().find_map(|(dx, dy)| {
                    let other = self
                        .at(x + dx, y + dy)
                        .filter(|&o| grain.falls_through(o))?;
                    Some((x + dx, y + dy, other))
                });
                if let Some((nx, ny, other)) = free {
                    self.put(nx, ny, grain);
                    self.put(x, y, other);
                }
            }
            Fire(time) => {
                for (dx, dy) in around {
                    match self.at(x + dx, y + dy) {
                        Some(Water) => {
                            self.put(x, y, Smoke(60));
                            self.put(x + dx, y + dy, Smoke(90));
                            return;
                        }
                        Some(other) if self.dice.below(256) < other.burns() => {
                            let time = if other == Wood { 200 } else { 40 };
                            self.put(x + dx, y + dy, Fire(time));
                        }
                        _ => {}
                    }
                }
                let after = match time {
                    0 if self.dice.below(3) == 0 => Smoke(80),
                    0 => Air,
                    _ => Fire(time - 1),
                };
                self.put(x, y, after);
                if time % 8 == 4 && self.at(x, y - 1) == Some(Air) {
                    self.put(x, y - 1, Fire(6));
                }
            }
            Smoke(0) => self.put(x, y, Air),
            Smoke(time) => {
                let up = [(0, -1), (side, -1), (side, 0)];
                let free = up
                    .into_iter()
                    .find(|(dx, dy)| self.at(x + dx, y + dy) == Some(Air));
                self.put(x, y, if free.is_some() { Air } else { Smoke(time - 1) });
                if let Some((dx, dy)) = free {
                    self.put(x + dx, y + dy, Smoke(time - 1));
                }
            }
            Plant => {
                let (dx, dy) = around[self.dice.below(4) as usize];
                if self.at(x + dx, y + dy) == Some(Water) && self.dice.below(8) == 0 {
                    self.put(x + dx, y + dy, Plant);
                }
            }
        }
    }
}

impl Simulation for World {
    /// [seed]
    fn start(config: &[f32]) -> Self {
        let mut world = World {
            grains: vec![Air; WIDTH * HEIGHT],
            moved: vec![false; WIDTH * HEIGHT],
            dice: SplitMix64::new(config.first().map_or(1, |s| *s as u64)),
            time: 0,
        };
        // A house, a bowl of water and a garden.
        for x in 0..46 {
            world.put(40 + x, 150, Wood);
            world.put(40 + x, 188, Wood);
            for y in [151, 152, 189, 190] {
                world.put(40 + x, y, Wood);
            }
        }
        for y in 150..HEIGHT as isize {
            for x in [40, 41, 84, 85] {
                world.put(x, y, Wood);
            }
        }
        for i in 0..50isize {
            for thick in 0..3 {
                world.put(180 + i / 3, 100 + i + thick, Wood);
                world.put(270 - i / 3, 100 + i + thick, Wood);
            }
        }
        for x in 196..255 {
            (0..3).for_each(|y| world.put(x, 150 + y, Wood));
        }
        for x in 204..247 {
            (125..150).for_each(|y| world.put(x, y, Water));
        }
        for x in (110..170).step_by(6) {
            world.put(x, HEIGHT as isize - 1, Plant);
        }
        world
    }

    /// [painting, x, y, material, radius, taps open]
    fn step(&mut self, input: &[f32]) {
        let &[painting, x, y, material, radius, taps] = input else {
            return;
        };
        self.time += 1;
        self.moved.fill(false);
        if painting > 0.0 {
            let (x, y) = ((x * WIDTH as f32) as isize, (y * HEIGHT as f32) as isize);
            self.disk(
                x,
                y,
                (radius as isize).clamp(1, 20),
                Grain::from_number(material),
            );
        }
        if taps > 0.0 {
            self.disk(140, 4, 2, Sand);
            self.disk(300, 4, 1, Water);
        }
        // From the bottom up, so that a grain falls one place at a time, and
        // changing the side, so that nobody prefers the left.
        for y in (0..HEIGHT).rev() {
            for i in 0..WIDTH {
                let x = if self.time.is_multiple_of(2) {
                    i
                } else {
                    WIDTH - 1 - i
                };
                if !self.moved[y * WIDTH + x] {
                    self.live(x as isize, y as isize);
                }
            }
        }
    }

    fn draw(&self) -> Vec<u8> {
        let paint = |(i, grain): (usize, &Grain)| {
            // A little grain in the color, always the same for the same place.
            let noise = (i.wrapping_mul(2_654_435_761) >> 13 & 15) as i32;
            let [r, g, b] = match *grain {
                Air => [18, 12, 14],
                Sand => [214 + noise, 160 + noise, 88],
                Water => [40, 110 + noise, 190 + noise],
                Wood => [104 + noise, 66 + noise, 42],
                Fire(time) => [255, 90 + i32::from(time % 16) * 8, 30],
                Smoke(time) => [40 + i32::from(time) / 2; 3],
                Plant => [60 + noise, 140 + noise, 70],
            };
            [r as u8, g as u8, b as u8, 255]
        };
        self.grains.iter().enumerate().flat_map(paint).collect()
    }
}

labkit::simulation_demo!(World);

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet() -> World {
        let mut world = World::start(&[1.0]);
        world.grains.fill(Air);
        world
    }

    fn wait(world: &mut World, steps: u32) {
        (0..steps).for_each(|_| world.step(&[0.0; 6]));
    }

    fn count(world: &World, wanted: fn(&Grain) -> bool) -> usize {
        world.grains.iter().filter(|g| wanted(g)).count()
    }

    #[test]
    fn sand_sinks_and_nothing_is_lost() {
        let mut world = quiet();
        for y in 150..200 {
            (0..WIDTH as isize).for_each(|x| world.put(x, y, Water));
        }
        (0..50).for_each(|y| world.put(100, y, Sand));
        wait(&mut world, 400);
        assert_eq!(count(&world, |g| *g == Sand), 50);
        assert_eq!(count(&world, |g| *g == Water), 50 * WIDTH);
        assert_eq!(world.at(100, 199), Some(Sand));
    }

    #[test]
    fn fire_eats_wood_and_ends() {
        let mut world = quiet();
        (0..40).for_each(|x| world.put(x, 100, Wood));
        world.put(0, 100, Fire(200));
        wait(&mut world, 6000);
        // It can stop halfway by bad luck, like a real one, but never burns forever.
        assert_eq!(count(&world, |g| !matches!(g, Air | Wood)), 0);
        assert!(count(&world, |g| *g == Wood) < 20);
    }

    #[test]
    fn water_puts_out_fire() {
        let mut world = quiet();
        (0..20).for_each(|x| world.put(x, 199, Water));
        world.put(10, 199, Fire(200));
        wait(&mut world, 3);
        assert_eq!(count(&world, |g| matches!(g, Fire(_))), 0);
    }
}
