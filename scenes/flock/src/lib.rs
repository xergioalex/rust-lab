//! A murmuration. Every bird looks only at some neighbors, and nobody leads.
use common::{Global, Rng};

/// Side of the grid that says who is near. The sky wraps around it.
const GRID: usize = 32;
const SIDE: f32 = 0.11;
/// Real starlings follow about seven neighbors, and not all that they see.
const FRIENDS: u32 = 7;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Bird {
    at: [f32; 3],
    fear: f32,
    to: [f32; 3],
    wing: f32,
}

struct Sky {
    /// Everybody reads this one…
    now: Vec<Bird>,
    /// …and only this one is written. Nobody sees a half-made picture.
    next: Vec<Bird>,
    first: Vec<u32>,
    time: f32,
}

static SKY: Global<Sky> = Global::new();

fn cell(at: &[f32; 3]) -> usize {
    let k = |v: f32| (v / SIDE).floor() as i32 as usize & (GRID - 1);
    (k(at[2]) * GRID + k(at[1])) * GRID + k(at[0])
}

impl Sky {
    fn new(count: usize, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let now = (0..count)
            .map(|_| Bird {
                at: [
                    rng.normal() * 0.7,
                    0.9 + rng.normal() * 0.22,
                    rng.normal() * 0.4,
                ],
                fear: 0.0,
                to: [
                    0.6 + rng.normal() * 0.1,
                    rng.normal() * 0.1,
                    rng.normal() * 0.1,
                ],
                wing: rng.unit() * 6.0,
            })
            .collect::<Vec<_>>();
        Self {
            next: now.clone(),
            now,
            first: vec![0; GRID * GRID * GRID + 1],
            time: 0.0,
        }
    }

    /// Puts together the birds that are together, so a cell is one slice.
    fn sort(&mut self) {
        self.first.fill(0);
        for bird in &self.now {
            self.first[cell(&bird.at) + 1] += 1;
        }
        for k in 1..self.first.len() {
            self.first[k] += self.first[k - 1];
        }
        let mut free = self.first.clone();
        for bird in &self.now {
            let slot = &mut free[cell(&bird.at)];
            self.next[*slot as usize] = *bird;
            *slot += 1;
        }
        std::mem::swap(&mut self.now, &mut self.next);
    }

    /// The hawk flies along a ray: from `eye` in the direction `ray`.
    fn step(&mut self, dt: f32, eye: [f32; 3], ray: [f32; 3], hawk: f32, order: f32) {
        self.time += dt;
        self.sort();
        let t = self.time;
        let heart = [
            (t * 0.17).sin() * 0.75 - 0.15,
            0.98 + (t * 0.31).sin() * 0.14,
            (t * 0.29).cos() * 0.5,
        ];
        let (now, first) = (&self.now, &self.first);
        for (index, (bird, out)) in now.iter().zip(&mut self.next).enumerate() {
            let mut push = [0.0f32; 3];
            let (mut mean, mut near, mut fear, mut friends) =
                ([0.0f32; 3], [0.0f32; 3], 0.0f32, 0u32);
            let base = bird.at.map(|v| (v / SIDE).floor() as i32);
            // It starts to look in a different corner each time, or all would prefer one side.
            let turn = index.wrapping_mul(7) % 27;
            'look: for step in 0..27 {
                let c = (step * 10 + turn) % 27;
                let k = [c % 3, c / 3 % 3, c / 9].map(|v| v as i32 - 1);
                let g = [0, 1, 2].map(|a| (base[a] + k[a]) as usize & (GRID - 1));
                let place = (g[2] * GRID + g[1]) * GRID + g[0];
                let (from, to) = (first[place] as usize, first[place + 1] as usize);
                let skip = if to - from > 6 {
                    index % (to - from - 5)
                } else {
                    0
                };
                for other in &now[from + skip..to.min(from + skip + 3)] {
                    let d = [0, 1, 2].map(|a| other.at[a] - bird.at[a]);
                    let far = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                    if far == 0.0 || far > SIDE * SIDE {
                        continue;
                    }
                    for a in 0..3 {
                        mean[a] += other.to[a];
                        near[a] += d[a];
                        push[a] -= d[a] * (0.011 / (far + 0.0002));
                    }
                    fear = fear.max(other.fear);
                    friends += 1;
                    if friends >= FRIENDS {
                        break 'look;
                    }
                }
            }
            if friends > 0 {
                let k = 1.0 / friends as f32;
                for a in 0..3 {
                    push[a] += (mean[a] * k - bird.to[a]) * 3.2 * order + near[a] * k * 4.0;
                }
            }
            // Far from the heart of the flock they come back. Inside, they are free.
            let away = [0, 1, 2].map(|a| (heart[a] - bird.at[a]) / [0.95, 0.30, 0.5][a]);
            let gone = (away[0] * away[0] + away[1] * away[1] + away[2] * away[2]).sqrt();
            let pull = (gone - 0.55).max(0.0) * 3.4 / gone.max(1e-4);
            for a in 0..3 {
                push[a] += away[a] * pull;
            }
            // Currents in the air, that change slowly: they make the folds and the ropes.
            let p = bird.at;
            push[0] += ((p[1] * 6.1 + t * 0.7).sin() + (p[2] * 4.3 - t * 0.5).cos()) * 0.95;
            push[1] += ((p[0] * 4.7 + t * 0.6).sin() + (p[2] * 5.2 + t * 0.4).cos()) * 0.60;
            push[2] += ((p[0] * 3.9 - t * 0.8).sin() + (p[1] * 5.6 + t * 0.3).cos()) * 0.85;
            // The fear passes from one to the next, faster than any of them flies.
            let mut scared = (fear * 0.93).min(bird.fear.max(fear * 0.9)) * (1.0 - dt * 2.2);
            if hawk > 0.0 {
                let d = [0, 1, 2].map(|a| bird.at[a] - eye[a]);
                let along = d[0] * ray[0] + d[1] * ray[1] + d[2] * ray[2];
                let off = [0, 1, 2].map(|a| d[a] - ray[a] * along);
                let far = (off[0] * off[0] + off[1] * off[1] + off[2] * off[2]).sqrt();
                let reach = 0.17 + hawk * 0.2;
                if far < reach {
                    let k = (1.0 - far / reach) * (9.0 + hawk * 26.0) / (far + 0.02);
                    for a in 0..3 {
                        push[a] += off[a] * k;
                    }
                    scared = 1.0;
                }
            }
            if bird.at[1] < 0.3 {
                push[1] += (0.3 - bird.at[1]) * 22.0;
            }
            let mut to = [0, 1, 2].map(|a| bird.to[a] + push[a] * dt);
            let speed = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2])
                .sqrt()
                .max(1e-5);
            let want = speed.clamp(0.42, 0.82 + scared * 0.5);
            to = to.map(|v| v * want / speed);
            *out = Bird {
                at: [0, 1, 2].map(|a| bird.at[a] + to[a] * dt),
                fear: scared,
                to,
                wing: bird.wing + dt * (13.0 + scared * 14.0),
            };
        }
        std::mem::swap(&mut self.now, &mut self.next);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init(count: usize, seed: u32) {
    SKY.set(Sky::new(count, seed));
}
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn step(
    dt: f32,
    ex: f32,
    ey: f32,
    ez: f32,
    rx: f32,
    ry: f32,
    rz: f32,
    hawk: f32,
    order: f32,
) {
    SKY.get().step(dt, [ex, ey, ez], [rx, ry, rz], hawk, order);
}
#[unsafe(no_mangle)]
pub extern "C" fn keep(count: usize) {
    SKY.get().now.truncate(count);
    SKY.get().next.truncate(count);
}
#[unsafe(no_mangle)]
pub extern "C" fn birds() -> *const Bird {
    SKY.get().now.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm(order: f32) -> f32 {
        let mut sky = Sky::new(3000, 4);
        for bird in &mut sky.now {
            let a = bird.wing;
            bird.to = [a.cos() * 0.6, 0.0, a.sin() * 0.6];
        }
        for _ in 0..240 {
            sky.step(0.016, [0.0; 3], [0.0, 0.0, 1.0], 0.0, order);
        }
        // How much each bird agrees with the next one of its cell.
        let pairs = sky
            .now
            .windows(2)
            .filter(|p| cell(&p[0].at) == cell(&p[1].at));
        let (mut sum, mut count) = (0.0, 0.0f32);
        for pair in pairs {
            let l = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            let (a, b) = (pair[0].to, pair[1].to);
            sum += (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (l(a) * l(b));
            count += 1.0;
        }
        sum / count.max(1.0)
    }

    #[test]
    fn neighbors_end_in_agreement() {
        assert!(calm(1.0) > 0.8, "{}", calm(1.0));
    }

    #[test]
    fn nobody_gets_lost_and_everything_is_a_number() {
        let mut sky = Sky::new(2000, 8);
        for k in 0..900 {
            sky.step(
                0.03,
                [0.0, 0.9, 3.0],
                [0.0, 0.0, -1.0],
                (k % 3) as f32 / 2.0,
                1.0,
            );
        }
        assert_eq!(sky.now.len(), 2000);
        assert!(
            sky.now
                .iter()
                .all(|b| b.at.iter().all(|v| v.is_finite() && v.abs() < 6.0))
        );
    }
}
