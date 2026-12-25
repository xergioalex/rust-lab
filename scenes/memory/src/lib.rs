//! A wall of memory. Your program owns one box of it. What happens when it writes outside?
use common::{Global, Rng};

pub const WIDE: usize = 176;
pub const HIGH: usize = 100;
const TOTAL: usize = WIDE * HIGH;
const SPARKS: usize = 6000;

/// Four bytes for each place: letter, light, damage, owner.
type Cell = [u8; 4];

#[derive(Clone, Copy, Default)]
struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: f32,
}

struct Wall {
    rng: Rng,
    cells: Vec<Cell>,
    clean: Vec<u8>,
    heat: Vec<f32>,
    /// What spreads after a bad write: programs that trust the broken bytes.
    sick: Vec<u32>,
    sparks: Vec<Spark>,
    out: Vec<f32>,
    alive: usize,
    broken: u32,
    refused: u32,
    /// The box of the visitor: left, top, right, bottom.
    mine: [usize; 4],
    flash: f32,
}

static WALL: Global<Wall> = Global::new();

const NEIGHBORS: [&str; 8] = [
    "balance=48210.55;owner=ana;",
    "password=tamales44;user=luis;",
    "session=9f3ac1e07b;admin=no;",
    "photo:familia-2019.jpg;",
    "card=**** 4407;expires=08/29;",
    "return to 0x7ffe4c10;",
    "message: nos vemos el viernes;",
    "key=c2VjcmV0;level=7;",
];

impl Wall {
    fn new(seed: u32) -> Self {
        let mine = [WIDE / 2 - 24, HIGH / 2 - 13, WIDE / 2 + 24, HIGH / 2 + 11];
        let mut cells = vec![[b' ', 0, 0, 0]; TOTAL];
        for y in 0..HIGH {
            for x in 0..WIDE {
                // Bricks of memory, and each one belongs to somebody.
                let (row, shift) = (y / 5, (y / 5) % 2 * 14);
                let brick = (x + shift) / 28 + row * 7;
                let owner = 1 + brick * 5 % 8;
                let text = NEIGHBORS[owner - 1].as_bytes();
                let at = (y % 5) * 28 + (x + shift) % 28;
                cells[y * WIDE + x] = [text[at % text.len()], 0, 0, owner as u8];
            }
        }
        for y in mine[1]..mine[3] {
            for x in mine[0]..mine[2] {
                cells[y * WIDE + x] = [b'.', 0, 0, 0];
            }
        }
        Self {
            rng: Rng::new(seed),
            clean: cells.iter().map(|c| c[0]).collect(),
            cells,
            heat: vec![0.0; TOTAL],
            sick: vec![],
            sparks: vec![Spark::default(); SPARKS],
            out: vec![0.0; SPARKS * 4],
            alive: 0,
            broken: 0,
            refused: 0,
            mine,
            flash: 0.0,
        }
    }

    fn owns(&self, x: usize, y: usize) -> bool {
        let [left, top, right, bottom] = self.mine;
        (left..right).contains(&x) && (top..bottom).contains(&y)
    }

    fn spark(&mut self, x: f32, y: f32, vx: f32, vy: f32, color: f32) {
        let life = self.rng.range(0.4, 1.3);
        let k = if self.alive < SPARKS {
            self.alive += 1;
            self.alive - 1
        } else {
            self.rng.next() as usize % SPARKS
        };
        self.sparks[k] = Spark {
            x,
            y,
            vx,
            vy,
            life,
            color,
        };
    }

    fn damage(&mut self, k: usize) {
        let letter = 33 + (self.rng.next() % 94) as u8;
        let cell = &mut self.cells[k];
        if cell[2] == 0 {
            self.broken += 1;
            self.sick.push(k as u32);
        }
        cell[0] = letter;
        cell[2] = 255;
        self.heat[k] = 1.0;
    }

    /// Writes around a point. With `checked`, only the owner can write.
    fn write(&mut self, x: f32, y: f32, reach: f32, checked: bool) {
        let r = reach.ceil() as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                let far = ((dx * dx) as f32 + (dy * dy) as f32 * 1.6) > reach * reach;
                if far || px < 0 || py < 0 || px >= WIDE as i32 || py >= HIGH as i32 {
                    continue;
                }
                let (ux, uy) = (px as usize, py as usize);
                let k = uy * WIDE + ux;
                if self.owns(ux, uy) {
                    self.cells[k][0] = 33 + (self.rng.next() % 94) as u8;
                    self.heat[k] = 0.9;
                } else if !checked && self.rng.unit() < 0.35 {
                    self.damage(k);
                    let (a, b) = (self.rng.normal() * 9.0, self.rng.normal() * 9.0);
                    self.spark(ux as f32 + 0.5, uy as f32 + 0.5, a, b, 1.0);
                }
            }
        }
        if checked && !self.owns(x.max(0.0) as usize, y.max(0.0) as usize) {
            self.refused += 1;
            self.flash = 1.0;
            // The write hits the wall of its own box and comes back.
            let [left, top, right, bottom] = self.mine.map(|v| v as f32);
            let (hx, hy) = (x.clamp(left, right), y.clamp(top, bottom));
            let (nx, ny) = (hx - x, hy - y);
            let l = (nx * nx + ny * ny).sqrt().max(0.01);
            for _ in 0..26 {
                let (s, a) = (self.rng.range(4.0, 38.0), self.rng.normal() * 0.7);
                let (c, d) = (nx / l, ny / l);
                let v = (c * a.cos() - d * a.sin(), c * a.sin() + d * a.cos());
                let spread = self.rng.normal() * 1.2;
                self.spark(
                    hx + d.abs() * spread,
                    hy + c.abs() * spread,
                    v.0 * s,
                    v.1 * s * 0.6,
                    0.0,
                );
            }
        }
    }

    fn step(&mut self, dt: f32, spread: f32) {
        self.flash = (self.flash - dt * 2.5).max(0.0);
        // Broken bytes are read by others, who then write in wrong places.
        let tries = ((self.sick.len() as f32) * spread * dt).min(500.0);
        let whole = tries as usize + usize::from(self.rng.unit() < tries.fract());
        for _ in 0..whole {
            let k = self.sick[self.rng.next() as usize % self.sick.len()] as usize;
            let far = if self.rng.unit() < 0.03 { 26.0 } else { 1.6 };
            let x = (k % WIDE) as f32 + self.rng.normal() * far;
            let y = (k / WIDE) as f32 + self.rng.normal() * far * 0.7;
            if x >= 0.0 && y >= 0.0 && (x as usize) < WIDE && (y as usize) < HIGH {
                self.damage(y as usize * WIDE + x as usize);
            }
        }
        for (heat, cell) in self.heat.iter_mut().zip(&mut self.cells) {
            *heat *= 1.0 - (dt * 1.8).min(0.9);
            cell[1] = (*heat * 255.0) as u8;
        }
        let mut k = 0;
        while k < self.alive {
            let s = &mut self.sparks[k];
            s.life -= dt;
            s.vy += 26.0 * dt;
            s.vx *= 1.0 - dt * 1.4;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            if s.life <= 0.0 {
                self.alive -= 1;
                self.sparks[k] = self.sparks[self.alive];
            } else {
                k += 1;
            }
        }
        for (out, s) in self
            .out
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(&self.sparks[..self.alive])
        {
            out.copy_from_slice(&[s.x, s.y, s.life, s.color]);
        }
    }

    fn repair(&mut self) {
        for (cell, clean) in self.cells.iter_mut().zip(&self.clean) {
            cell[0] = *clean;
            cell[2] = 0;
        }
        self.sick.clear();
        self.broken = 0;
        self.refused = 0;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init(seed: u32) {
    WALL.set(Wall::new(seed));
}
#[unsafe(no_mangle)]
pub extern "C" fn put(x: f32, y: f32, reach: f32, checked: u32) {
    WALL.get().write(x, y, reach, checked != 0);
}
#[unsafe(no_mangle)]
pub extern "C" fn step(dt: f32, spread: f32) {
    WALL.get().step(dt, spread);
}
#[unsafe(no_mangle)]
pub extern "C" fn repair() {
    WALL.get().repair();
}
#[unsafe(no_mangle)]
pub extern "C" fn cells() -> *const u8 {
    WALL.get().cells.as_ptr().cast()
}
#[unsafe(no_mangle)]
pub extern "C" fn sparks() -> *const f32 {
    WALL.get().out.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn alive() -> usize {
    WALL.get().alive
}
#[unsafe(no_mangle)]
pub extern "C" fn broken() -> u32 {
    WALL.get().broken
}
#[unsafe(no_mangle)]
pub extern "C" fn refused() -> u32 {
    WALL.get().refused
}
#[unsafe(no_mangle)]
pub extern "C" fn flash() -> f32 {
    WALL.get().flash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checked_write_never_leaves_its_box() {
        let mut wall = Wall::new(1);
        for k in 0..4000 {
            wall.write((k * 37 % WIDE) as f32, (k * 13 % HIGH) as f32, 4.0, true);
            wall.step(0.016, 5.0);
        }
        assert_eq!(wall.broken, 0);
        assert!(wall.refused > 0);
    }

    #[test]
    fn a_free_write_breaks_the_neighbors_and_goes_on_alone() {
        let mut wall = Wall::new(1);
        for _ in 0..10 {
            wall.write(8.0, 8.0, 4.0, false);
        }
        let first = wall.broken;
        assert!(first > 0);
        for _ in 0..600 {
            wall.step(0.016, 3.0);
        }
        assert!(wall.broken > first * 2, "{first} {}", wall.broken);
        wall.repair();
        assert_eq!(wall.broken, 0);
        assert!(wall.cells.iter().all(|c| c[2] == 0));
    }
}
