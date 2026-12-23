//! A flock with no leader. Each bird looks at the few that are close to it.

use labkit::{Simulation, SplitMix64};

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 500.0;
/// How far a bird can see. It is also the side of the squares of the map.
const SIGHT: f32 = 12.0;
const COLUMNS: usize = (WIDTH / SIGHT) as usize + 1;
const ROWS: usize = (HEIGHT / SIGHT) as usize + 1;
/// With more neighbors than this the flock does not look better.
const ENOUGH: u32 = 40;

#[derive(Clone, Copy)]
struct Bird {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

pub struct Flock {
    birds: Vec<Bird>,
    next: Vec<Bird>,
    /// Where the birds of each square begin in `order`.
    starts: Vec<u32>,
    order: Vec<u32>,
    light: Vec<u8>,
}

fn square(bird: &Bird) -> usize {
    (bird.y / SIGHT) as usize * COLUMNS + (bird.x / SIGHT) as usize
}

impl Flock {
    /// Puts each bird in its square, without asking for new memory.
    fn draw_map(&mut self) {
        self.starts.fill(0);
        for bird in &self.birds {
            self.starts[square(bird) + 1] += 1;
        }
        for i in 1..self.starts.len() {
            self.starts[i] += self.starts[i - 1];
        }
        let mut free = self.starts.clone();
        for (i, bird) in self.birds.iter().enumerate() {
            let place = &mut free[square(bird)];
            self.order[*place as usize] = i as u32;
            *place += 1;
        }
    }

    fn neighbors(&self, bird: &Bird) -> impl Iterator<Item = &Bird> {
        let (column, row) = ((bird.x / SIGHT) as usize, (bird.y / SIGHT) as usize);
        let rows = row.saturating_sub(1)..(row + 2).min(ROWS);
        rows.flat_map(move |row| {
            let first = self.starts[row * COLUMNS + column.saturating_sub(1)] as usize;
            let last = self.starts[row * COLUMNS + (column + 1).min(COLUMNS - 1) + 1] as usize;
            &self.order[first..last]
        })
        .map(|&i| &self.birds[i as usize])
    }
}

/// What the visitor chooses.
struct Rules {
    apart: f32,
    alike: f32,
    together: f32,
    /// Positive follows the pointer, negative runs away from it.
    pointer: f32,
    at: (f32, f32),
}

fn fly(bird: &Bird, flock: &Flock, rules: &Rules) -> Bird {
    let (mut count, mut x, mut y, mut vx, mut vy, mut ax, mut ay) = (0, 0., 0., 0., 0., 0., 0.);
    for other in flock.neighbors(bird) {
        let (dx, dy) = (other.x - bird.x, other.y - bird.y);
        let distance = dx * dx + dy * dy;
        if distance == 0.0 || distance > SIGHT * SIGHT {
            continue;
        }
        (x, y, vx, vy) = (x + dx, y + dy, vx + other.vx, vy + other.vy);
        if distance < 49.0 {
            (ax, ay) = (ax - dx / distance, ay - dy / distance);
        }
        count += 1;
        if count == ENOUGH {
            break;
        }
    }
    let mut new = *bird;
    if count > 0 {
        let n = count as f32;
        new.vx += ax * rules.apart + (vx / n - bird.vx) * rules.alike + x / n * rules.together;
        new.vy += ay * rules.apart + (vy / n - bird.vy) * rules.alike + y / n * rules.together;
    }
    let (dx, dy) = (rules.at.0 - bird.x, rules.at.1 - bird.y);
    let distance = (dx * dx + dy * dy).sqrt().max(1.0);
    if rules.pointer != 0.0 && distance < 160.0 {
        let pull = rules.pointer * 0.12 * (1.0 - distance / 160.0);
        new.vx += dx / distance * pull;
        new.vy += dy / distance * pull;
    }
    // Turn back softly before the border.
    new.vx += 0.06 * (f32::from(new.x < 40.0) - f32::from(new.x > WIDTH - 40.0));
    new.vy += 0.06 * (f32::from(new.y < 40.0) - f32::from(new.y > HEIGHT - 40.0));

    let speed = (new.vx * new.vx + new.vy * new.vy).sqrt().max(0.001);
    let wanted = speed.clamp(0.9, 2.2) / speed;
    (new.vx, new.vy) = (new.vx * wanted, new.vy * wanted);
    new.x = (new.x + new.vx).clamp(0.0, WIDTH - 1.0);
    new.y = (new.y + new.vy).clamp(0.0, HEIGHT - 1.0);
    new
}

impl Simulation for Flock {
    /// [seed, birds]
    fn start(config: &[f32]) -> Self {
        let mut dice = SplitMix64::new(config.first().map_or(1, |s| *s as u64));
        let count = config.get(1).map_or(1000, |n| *n as usize).clamp(1, 20_000);
        let birds: Vec<Bird> = (0..count)
            .map(|_| Bird {
                x: dice.next_f32() * (WIDTH - 1.0),
                y: dice.next_f32() * (HEIGHT - 1.0),
                vx: dice.next_f32() * 2.0 - 1.0,
                vy: dice.next_f32() * 2.0 - 1.0,
            })
            .collect();
        Flock {
            next: birds.clone(),
            order: vec![0; birds.len()],
            starts: vec![0; COLUMNS * ROWS + 1],
            light: vec![0; WIDTH as usize * HEIGHT as usize],
            birds,
        }
    }

    /// [apart, alike, together, pointer, x, y], with x and y from 0 to 1.
    fn step(&mut self, input: &[f32]) {
        let &[apart, alike, together, pointer, x, y] = input else {
            return;
        };
        let at = (x * WIDTH, y * HEIGHT);
        let rules = Rules {
            apart,
            alike,
            together,
            pointer,
            at,
        };
        self.draw_map();
        let mut next = std::mem::take(&mut self.next);
        for (new, bird) in next.iter_mut().zip(&self.birds) {
            *new = fly(bird, self, &rules);
        }
        self.next = std::mem::replace(&mut self.birds, next);

        for light in &mut self.light {
            *light -= light.div_ceil(5);
        }
        for bird in &self.birds {
            let place = bird.y as usize * WIDTH as usize + bird.x as usize;
            self.light[place] = self.light[place].saturating_add(190);
            let behind = (bird.y - bird.vy * 0.8).max(0.0) as usize * WIDTH as usize
                + (bird.x - bird.vx * 0.8).max(0.0) as usize;
            self.light[behind] = self.light[behind].saturating_add(90);
        }
    }

    fn draw(&self) -> Vec<u8> {
        let mut picture = vec![0; self.light.len() * 4];
        for (pixel, &light) in picture.as_chunks_mut::<4>().0.iter_mut().zip(&self.light) {
            let l = u32::from(light);
            let [r, g, b] = [18 + l * 237 / 255, 12 + l * 168 / 255, 16 + l * 96 / 255];
            *pixel = [r as u8, g as u8, b as u8, 255];
        }
        picture
    }
}

labkit::simulation_demo!(Flock);

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: [f32; 6] = [0.35, 0.06, 0.0012, 0.0, 0.5, 0.5];

    /// 0 when each bird goes its own way, 1 when neighbors agree.
    fn harmony(flock: &Flock) -> f32 {
        let (mut sum, mut pairs) = (0.0, 0.0);
        for bird in flock.birds.iter().step_by(7) {
            for other in flock.neighbors(bird).take(8) {
                let dot = bird.vx * other.vx + bird.vy * other.vy;
                sum += dot / (bird.vx.hypot(bird.vy) * other.vx.hypot(other.vy));
                pairs += 1.0;
            }
        }
        sum / pairs
    }

    #[test]
    fn order_appears_alone() {
        let mut flock = Flock::start(&[3.0, 3000.0]);
        flock.draw_map();
        let before = harmony(&flock);
        (0..300).for_each(|_| flock.step(&RULES));
        flock.draw_map();
        assert!(
            harmony(&flock) > before + 0.3,
            "{before} {}",
            harmony(&flock)
        );
    }

    #[test]
    fn nobody_leaves_even_when_pushed() {
        let mut flock = Flock::start(&[3.0, 500.0]);
        (0..500).for_each(|_| flock.step(&[5.0, 0.0, 0.0, -50.0, 0.5, 0.5]));
        assert!(
            flock
                .birds
                .iter()
                .all(|b| b.x >= 0.0 && b.x < WIDTH && b.y < HEIGHT)
        );
    }
}
