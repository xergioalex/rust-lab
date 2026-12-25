//! Conway's Game of Life with a million cells. Each cell is one bit, so 64 of
//! them live and die in one operation.

use labkit::{Simulation, SplitMix64};

const SIDE: usize = 1024;
const WORDS: usize = SIDE / 64;
/// The warmth of a living cell. The others are always colder.
const ALIVE: u8 = 255;

pub struct Life {
    cells: Vec<u64>,
    next: Vec<u64>,
    /// A dead cell stays warm for a while, so the eye can follow it.
    warm: Vec<u8>,
    dice: SplitMix64,
}

/// Adds three numbers of one bit, 64 times: gives the ones and the twos.
fn sum(a: u64, b: u64, c: u64) -> (u64, u64) {
    (a ^ b ^ c, (a & b) | (c & (a ^ b)))
}

impl Life {
    fn empty(seed: u64) -> Self {
        Life {
            cells: vec![0; WORDS * SIDE],
            next: vec![0; WORDS * SIDE],
            warm: vec![0; SIDE * SIDE],
            dice: SplitMix64::new(seed),
        }
    }

    fn set(&mut self, x: usize, y: usize) {
        self.cells[(y % SIDE) * WORDS + (x % SIDE) / 64] |= 1 << (x % 64);
    }

    fn draw_lines(&mut self, x: usize, y: usize, lines: &str) {
        for (dy, line) in lines.lines().enumerate() {
            for (dx, _) in line.char_indices().filter(|(_, c)| *c == '#') {
                self.set(x + dx, y + dy);
            }
        }
    }

    /// The edges touch the opposite edges.
    fn advance(&mut self) {
        for y in 0..SIDE {
            let row = |y: usize| &self.cells[(y % SIDE) * WORDS..][..WORDS];
            let (up, middle, down) = (row(y + SIDE - 1), row(y), row(y + 1));
            for w in 0..WORDS {
                // Bit 0 is the cell on the left, so "west" moves bits up.
                let west = |r: &[u64]| (r[w] << 1) | (r[(w + WORDS - 1) % WORDS] >> 63);
                let east = |r: &[u64]| (r[w] >> 1) | (r[(w + 1) % WORDS] << 63);
                let (a1, a2) = sum(west(up), up[w], east(up));
                let (b1, b2) = sum(west(down), down[w], east(down));
                let (c1, c2) = (west(middle) ^ east(middle), west(middle) & east(middle));
                let (ones, carry) = sum(a1, b1, c1);
                let (twos, fours) = sum(a2, b2, c2);
                let more = twos & carry;
                let twos = twos ^ carry;
                // Alive with three neighbors, or with two if it already was.
                self.next[y * WORDS + w] = twos & !fours & !more & (ones | middle[w]);
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
    }

    pub fn population(&self) -> u32 {
        self.cells.iter().map(|word| word.count_ones()).sum()
    }
}

const GUN: &str = "\
........................#...........
......................#.#...........
............##......##............##
...........#...#....##............##
##........#.....#...##..............
##........#...#.##....#.#...........
..........#.....#.......#...........
...........#...#....................
............##......................";

const GLIDER: &str = ".#.\n..#\n###";

impl Simulation for Life {
    /// [seed, start]: 0 is soup, 1 is glider guns, 2 is one small seed.
    fn start(config: &[f32]) -> Self {
        let seed = config.first().map_or(1, |s| *s as u64);
        let mut life = Life::empty(seed);
        match config.get(1).map_or(0, |k| *k as u32) {
            1 => {
                for i in 0..24 {
                    life.draw_lines(40 + (i % 4) * 250, 30 + (i / 4) * 165, GUN);
                }
            }
            2 => life.draw_lines(SIDE / 2, SIDE / 2, ".##\n##.\n.#."),
            _ => {
                for i in 0..life.cells.len() {
                    life.cells[i] = life.dice.next_u64() & life.dice.next_u64();
                }
            }
        }
        life
    }

    /// [generations, painting, x, y], with x and y from 0 to 1.
    fn step(&mut self, input: &[f32]) {
        let &[generations, painting, x, y] = input else {
            return;
        };
        for _ in 0..(generations as u32).min(64) {
            self.advance();
        }
        if painting > 0.0 {
            for _ in 0..12 {
                let near = |at: f32, dice: &mut SplitMix64| {
                    (at.clamp(0.0, 1.0) * SIDE as f32) as usize + dice.below(48) as usize + SIDE
                        - 24
                };
                let (x, y) = (near(x, &mut self.dice), near(y, &mut self.dice));
                self.draw_lines(x, y, GLIDER);
            }
        }
        for (warm, word) in self
            .warm
            .as_chunks_mut::<64>()
            .0
            .iter_mut()
            .zip(&self.cells)
        {
            for (x, warm) in warm.iter_mut().enumerate() {
                let alive = word >> x & 1 == 1;
                *warm = if alive {
                    ALIVE
                } else {
                    *warm - warm.div_ceil(12)
                };
            }
        }
    }

    fn draw(&self) -> Vec<u8> {
        let palette: [[u8; 4]; 256] = std::array::from_fn(|heat| match heat as u8 {
            ALIVE => [255, 214, 170, 255],
            _ => [
                (22 + heat * 150 / 255) as u8,
                (13 + heat * 40 / 255) as u8,
                16,
                255,
            ],
        });
        let mut picture = vec![0; SIDE * SIDE * 4];
        for (pixel, &warm) in picture.as_chunks_mut::<4>().0.iter_mut().zip(&self.warm) {
            *pixel = palette[usize::from(warm)];
        }
        picture
    }
}

labkit::simulation_demo!(Life);

#[cfg(test)]
mod tests {
    use super::*;

    impl Life {
        fn is_alive(&self, x: usize, y: usize) -> bool {
            self.cells[y * WORDS + x / 64] >> (x % 64) & 1 == 1
        }
    }

    /// The rules as people explain them, to compare.
    fn slowly(life: &Life) -> Vec<(usize, usize)> {
        let mut alive = Vec::new();
        for y in 0..SIDE {
            for x in 0..SIDE {
                let mut neighbors = 0;
                for (dx, dy) in [
                    (0, 0),
                    (1, 0),
                    (2, 0),
                    (0, 1),
                    (2, 1),
                    (0, 2),
                    (1, 2),
                    (2, 2),
                ] {
                    let (nx, ny) = ((x + SIDE + dx - 1) % SIDE, (y + SIDE + dy - 1) % SIDE);
                    neighbors += u8::from(life.is_alive(nx, ny));
                }
                if neighbors == 3 || neighbors == 2 && life.is_alive(x, y) {
                    alive.push((x, y));
                }
            }
        }
        alive
    }

    #[test]
    fn follows_the_rules_also_at_the_edges() {
        let mut life = Life::start(&[5.0, 0.0]);
        for _ in 0..2 {
            let expected = slowly(&life);
            life.advance();
            assert_eq!(life.population() as usize, expected.len());
            assert!(expected.iter().all(|&(x, y)| life.is_alive(x, y)));
        }
    }

    #[test]
    fn a_gun_makes_a_glider_every_thirty_generations() {
        let mut life = Life::empty(1);
        life.draw_lines(100, 100, GUN);
        assert_eq!(life.population(), 36);
        (0..300).for_each(|_| life.advance());
        assert_eq!(life.population(), 36 + 10 * 5);
    }
}
