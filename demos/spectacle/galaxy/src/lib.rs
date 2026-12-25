//! Two galaxies fall into each other. Far groups of stars count as one.

use labkit::{Simulation, SplitMix64};

const WIDTH: usize = 800;
const HEIGHT: usize = 500;
/// Two stars that touch do not pull with infinite force.
const SOFT: f32 = 9.0;
const PULL: f32 = 0.01;
/// What a star weighs. The heart of a galaxy weighs 9000.
const STAR: f32 = 0.25;

#[derive(Clone, Copy)]
struct Star {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    mass: f32,
    home: u8,
}

/// A square of the sky: its weight, its center and where its four parts begin.
#[derive(Clone, Copy, Default)]
struct Square {
    x: f32,
    y: f32,
    mass: f32,
    /// 0 when it has no parts. The first square is the root, so nobody points to it.
    parts: u32,
}

/// A tree without pointers: every square lives in one list.
struct Tree {
    squares: Vec<Square>,
    left: f32,
    top: f32,
    side: f32,
}

impl Tree {
    fn plant(stars: &[Star], squares: Vec<Square>) -> Tree {
        let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
        let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for star in stars {
            (left, right) = (left.min(star.x), right.max(star.x));
            (top, bottom) = (top.min(star.y), bottom.max(star.y));
        }
        let side = (right - left).max(bottom - top) + 1.0;
        let mut tree = Tree {
            squares,
            left,
            top,
            side,
        };
        tree.squares.clear();
        tree.squares.push(Square::default());
        for star in stars {
            tree.add(star.x, star.y, star.mass);
        }
        // Each square kept a sum. Now it becomes a center.
        for square in &mut tree.squares {
            if square.mass > 0.0 {
                square.x /= square.mass;
                square.y /= square.mass;
            }
        }
        tree
    }

    /// Goes down and leaves the weight of the star in every square on the way.
    fn add(&mut self, x: f32, y: f32, mass: f32) {
        let (mut at, mut half) = (0, self.side / 2.0);
        let (mut cx, mut cy) = (self.left + half, self.top + half);
        for _ in 0..18 {
            let square = &mut self.squares[at];
            let alone = square.mass == 0.0;
            let (old_x, old_y, old_mass) = (square.x, square.y, square.mass);
            square.x += x * mass;
            square.y += y * mass;
            square.mass += mass;
            if alone {
                return;
            }
            half /= 2.0;
            if self.squares[at].parts == 0 {
                self.squares[at].parts = self.squares.len() as u32;
                self.squares.extend([Square::default(); 4]);
                // The one that lived here alone also moves down.
                let (ox, oy) = (old_x / old_mass, old_y / old_mass);
                let part = usize::from(ox >= cx) + 2 * usize::from(oy >= cy);
                let child = self.squares[at].parts as usize + part;
                self.squares[child] = Square {
                    x: old_x,
                    y: old_y,
                    mass: old_mass,
                    parts: 0,
                };
            }
            let (right, down) = (x >= cx, y >= cy);
            at = self.squares[at].parts as usize + usize::from(right) + 2 * usize::from(down);
            cx += if right { half } else { -half };
            cy += if down { half } else { -half };
        }
    }

    /// The pull on a point. `doubt` says how large a far group can look.
    fn pull(&self, x: f32, y: f32, doubt: f32, stack: &mut Vec<(u32, f32)>) -> (f32, f32) {
        let (mut ax, mut ay) = (0.0, 0.0);
        stack.clear();
        stack.push((0, self.side));
        while let Some((at, side)) = stack.pop() {
            let square = self.squares[at as usize];
            if square.mass == 0.0 {
                continue;
            }
            let (dx, dy) = (square.x - x, square.y - y);
            let distance = dx * dx + dy * dy;
            if square.parts == 0 || side * side < doubt * doubt * distance {
                let soft = distance + SOFT;
                let force = PULL * square.mass / (soft * soft.sqrt());
                ax += dx * force;
                ay += dy * force;
            } else {
                stack.extend((0..4).map(|part| (square.parts + part, side / 2.0)));
            }
        }
        (ax, ay)
    }
}

pub struct Sky {
    stars: Vec<Star>,
    squares: Vec<Square>,
    light: Vec<[f32; 2]>,
}

/// A disk of stars that turn around a heavy center.
fn disk(stars: &mut Vec<Star>, dice: &mut SplitMix64, count: usize, home: u8, place: [f32; 5]) {
    let [x, y, vx, vy, radius] = place;
    let heavy = 9000.0;
    stars.push(Star {
        x,
        y,
        vx,
        vy,
        mass: heavy,
        home,
    });
    let turn = if home == 0 { 1.0 } else { -1.0 };
    for _ in 1..count {
        let r = radius * (0.06 + 0.94 * dice.next_f32().sqrt() * dice.next_f32().sqrt());
        let angle = dice.next_f32() * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        // The speed that keeps it in its circle.
        let inside = heavy + STAR * count as f32 * (r / radius);
        let speed = (PULL * inside * r * r / (r * r + SOFT).powf(1.5)).sqrt() * turn;
        stars.push(Star {
            x: x + cos * r,
            y: y + sin * r,
            vx: vx - sin * speed,
            vy: vy + cos * speed,
            mass: STAR,
            home,
        });
    }
}

impl Simulation for Sky {
    /// [seed, stars, speed of the meeting]
    fn start(config: &[f32]) -> Self {
        let &[seed, count, speed] = config else {
            panic!("the sky needs three numbers")
        };
        let mut dice = SplitMix64::new(seed as u64);
        let count = (count as usize).clamp(20, 12_000);
        let mut stars = Vec::with_capacity(count);
        disk(
            &mut stars,
            &mut dice,
            count * 3 / 5,
            0,
            [280.0, 285.0, speed * 0.4, -0.12, 125.0],
        );
        disk(
            &mut stars,
            &mut dice,
            count * 2 / 5,
            1,
            [560.0, 190.0, -speed * 0.6, 0.18, 85.0],
        );
        Sky {
            stars,
            squares: Vec::new(),
            light: vec![[0.0; 2]; WIDTH * HEIGHT],
        }
    }

    /// [doubt, hand, x, y]: the hand is a weight that the visitor carries.
    fn step(&mut self, input: &[f32]) {
        let &[doubt, hand, x, y] = input else { return };
        let tree = Tree::plant(&self.stars, std::mem::take(&mut self.squares));
        let mut stack = Vec::with_capacity(64);
        let (hx, hy) = (x * WIDTH as f32, y * HEIGHT as f32);
        for star in &mut self.stars {
            let (mut ax, mut ay) = tree.pull(star.x, star.y, doubt.clamp(0.0, 2.0), &mut stack);
            if hand > 0.0 {
                let (dx, dy) = (hx - star.x, hy - star.y);
                let soft = dx * dx + dy * dy + 400.0;
                let force = PULL * hand / (soft * soft.sqrt());
                (ax, ay) = (ax + dx * force, ay + dy * force);
            }
            (star.vx, star.vy) = (star.vx + ax, star.vy + ay);
            (star.x, star.y) = (star.x + star.vx, star.y + star.vy);
        }
        self.squares = tree.squares;

        for light in &mut self.light {
            // Below this it is black. Almost zero numbers are very slow.
            *light = light.map(|l| if l < 0.004 { 0.0 } else { l * 0.78 });
        }
        for star in &self.stars {
            let inside =
                (0.0..WIDTH as f32).contains(&star.x) && (0.0..HEIGHT as f32).contains(&star.y);
            if inside {
                let place = star.y as usize * WIDTH + star.x as usize;
                self.light[place][usize::from(star.home)] += 0.42;
            }
        }
    }

    fn draw(&self) -> Vec<u8> {
        let mut picture = [12, 8, 14, 255].repeat(WIDTH * HEIGHT);
        for (pixel, &[warm, cold]) in picture.as_chunks_mut::<4>().0.iter_mut().zip(&self.light) {
            // Most of the sky is empty.
            if warm + cold == 0.0 {
                continue;
            }
            // Many stars together go to white, and never beyond.
            let shine = |light: f32| light / (light + 0.9);
            let (w, c) = (shine(warm), shine(cold));
            let mix = |base: f32, a: f32, b: f32| (base + w * a + c * b).min(255.0) as u8;
            *pixel = [
                mix(12.0, 330.0, 130.0),
                mix(8.0, 210.0, 220.0),
                mix(14.0, 120.0, 340.0),
                255,
            ];
        }
        picture
    }
}

labkit::simulation_demo!(Sky);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shortcut_is_close_to_the_whole_sum() {
        let sky = Sky::start(&[1.0, 2000.0, 1.0]);
        let tree = Tree::plant(&sky.stars, Vec::new());
        let total: f32 = sky.stars.iter().map(|s| s.mass).sum();
        assert!((tree.squares[0].mass - total).abs() < total * 1e-4);
        let mut stack = Vec::new();
        for star in sky.stars.iter().step_by(97) {
            let (ex, ey) = tree.pull(star.x, star.y, 0.0, &mut stack);
            let (ax, ay) = tree.pull(star.x, star.y, 0.7, &mut stack);
            assert!((ax - ex).hypot(ay - ey) < 0.03 * ex.hypot(ey) + 1e-4);
        }
    }

    #[test]
    fn stars_in_the_same_place_do_not_break_the_tree() {
        let star = Star {
            x: 5.0,
            y: 5.0,
            vx: 0.0,
            vy: 0.0,
            mass: 1.0,
            home: 0,
        };
        let tree = Tree::plant(&[star; 50], Vec::new());
        assert!(tree.squares.iter().all(|s| s.x.is_finite()));
        assert_eq!(tree.squares[0].mass, 50.0);
    }
}
