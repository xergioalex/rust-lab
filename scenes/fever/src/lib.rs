//! A city of programs. A rewrite in one building convinces its neighbors.
use common::{Global, Rng};

/// How long a building works on itself, in seconds.
const WORK: f32 = 2.6;
/// One street every so many lots.
const BLOCK: usize = 6;

/// What the graphics card reads for each building.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Lot {
    x: f32,
    z: f32,
    wide: f32,
    deep: f32,
    height: f32,
    heat: f32,
    done: f32,
    seed: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Car {
    x: f32,
    z: f32,
    way: f32,
    kind: f32,
}

struct City {
    n: usize,
    rng: Rng,
    lots: Vec<Lot>,
    /// Height before, and progress of the work: below zero nobody has started.
    old: Vec<(f32, f32)>,
    /// From a place in the city to its building.
    at: Vec<u32>,
    burning: Vec<u32>,
    cars: Vec<Car>,
    light: Vec<f32>,
    done: u32,
}

static CITY: Global<City> = Global::new();

fn street(k: usize) -> bool {
    k.is_multiple_of(BLOCK)
}

impl City {
    fn new(n: usize, seed: u32, cars: usize) -> Self {
        let mut rng = Rng::new(seed);
        let half = n as f32 / 2.0;
        let hills: Vec<[f32; 4]> = (0..7)
            .map(|k| {
                let r = if k == 0 {
                    0.0
                } else {
                    rng.range(0.2, 0.75) * half
                };
                let a = rng.range(0.0, std::f32::consts::TAU);
                let tall = if k == 0 { 15.0 } else { rng.range(4.0, 11.0) };
                [r * a.cos(), r * a.sin(), tall * 1.5, rng.range(5.0, 13.0)]
            })
            .collect();
        let (mut lots, mut old, mut at) = (vec![], vec![], vec![u32::MAX; n * n]);
        for j in 0..n {
            for i in 0..n {
                let (x, z) = (i as f32 - half, j as f32 - half);
                let far = (x * x + z * z).sqrt() / half;
                if street(i) || street(j) || far > 0.99 - rng.unit() * 0.12 || rng.unit() < 0.06 {
                    continue;
                }
                let tall: f32 = hills
                    .iter()
                    .map(|[hx, hz, t, w]| {
                        t * (-((x - hx).powi(2) + (z - hz).powi(2)) / (w * w)).exp()
                    })
                    .sum();
                let height = 0.5 + rng.unit() * 0.9 + tall * rng.range(0.25, 1.0);
                at[j * n + i] = lots.len() as u32;
                old.push((height, -1.0));
                lots.push(Lot {
                    x,
                    z,
                    wide: rng.range(0.62, 0.92),
                    deep: rng.range(0.62, 0.92),
                    height,
                    heat: 0.0,
                    done: 0.0,
                    seed: rng.unit(),
                });
            }
        }
        let cars = (0..cars)
            .map(|_| {
                let lane = (rng.next() as usize % (n / BLOCK)) * BLOCK;
                let along = rng.range(-half, half);
                let across = lane as f32 - half;
                let side = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
                if rng.unit() < 0.5 {
                    Car {
                        x: along,
                        z: across + side * 0.2,
                        way: side,
                        kind: 0.0,
                    }
                } else {
                    Car {
                        x: across - side * 0.2,
                        z: along,
                        way: side,
                        kind: 1.0,
                    }
                }
            })
            .collect();
        Self {
            n,
            rng,
            lots,
            old,
            at,
            burning: vec![],
            cars,
            light: vec![0.0; n * n],
            done: 0,
        }
    }

    fn place(&self, x: i32, z: i32) -> Option<u32> {
        let n = self.n as i32;
        if x < 0 || z < 0 || x >= n || z >= n {
            return None;
        }
        Some(self.at[(z * n + x) as usize]).filter(|&k| k != u32::MAX)
    }

    fn catch(&mut self, k: u32) {
        let (_, work) = &mut self.old[k as usize];
        if *work < 0.0 {
            *work = 0.0;
            self.burning.push(k);
        }
    }

    fn ignite(&mut self, x: f32, z: f32, reach: f32) {
        let half = self.n as f32 / 2.0;
        let (cx, cz, r) = ((x + half) as i32, (z + half) as i32, reach.ceil() as i32);
        for dz in -r..=r {
            for dx in -r..=r {
                if ((dx * dx + dz * dz) as f32) <= reach * reach
                    && let Some(k) = self.place(cx + dx, cz + dz)
                {
                    self.catch(k);
                }
            }
        }
    }

    fn step(&mut self, dt: f32, speed: f32) {
        let half = self.n as f32 / 2.0;
        let mut news = vec![];
        for index in 0..self.burning.len() {
            let k = self.burning[index] as usize;
            let (height, work) = self.old[k];
            let t = (work + dt / WORK).min(1.0);
            self.old[k].1 = t;
            let lot = &mut self.lots[k];
            // It goes down to its foundations, and comes back a little taller.
            let shape = if t < 0.35 {
                1.0 - 0.75 * (t / 0.35)
            } else {
                let u = (t - 0.35) / 0.65;
                0.25 + (1.25 - 0.25) * (1.0 - (1.0 - u).powi(3))
            };
            lot.height = height * shape + 0.25 * t;
            lot.heat = (t * std::f32::consts::PI).sin().max(0.0).powf(0.6);
            lot.done = ((t - 0.3) / 0.5).clamp(0.0, 1.0);
            // Its neighbors see that it works. Some jump: somebody read about it far away.
            if t > 0.12 && self.rng.unit() < dt * speed {
                let jump = self.rng.unit() < 0.02;
                let reach = if jump { 26.0 } else { 2.3 };
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let r = self.rng.range(1.0, reach);
                let (x, z) = (lot.x + a.cos() * r + half, lot.z + a.sin() * r + half);
                if let Some(next) = self.place(x.round() as i32, z.round() as i32) {
                    news.push(next);
                }
            }
        }
        for k in news {
            self.catch(k);
        }
        let old = &self.old;
        let before = self.burning.len();
        self.burning.retain(|&k| old[k as usize].1 < 1.0);
        self.done += (before - self.burning.len()) as u32;

        for car in &mut self.cars {
            let along = if car.kind == 0.0 {
                &mut car.x
            } else {
                &mut car.z
            };
            *along += car.way * dt * 3.2;
            if along.abs() > half {
                *along = -half * car.way;
            }
        }
        // The light of the streets: what the buildings throw, blurred once and fading.
        for v in &mut self.light {
            *v *= 1.0 - (dt * 1.6).min(0.5);
        }
        for &k in &self.burning {
            let lot = &self.lots[k as usize];
            let (x, z) = ((lot.x + half) as usize, (lot.z + half) as usize);
            for (dx, dz, w) in [
                (0, 0, 1.0),
                (1, 0, 0.6),
                (0, 1, 0.6),
                (-1, 0, 0.6),
                (0, -1, 0.6),
            ] {
                let (i, j) = (x as i32 + dx, z as i32 + dz);
                if i >= 0 && j >= 0 && (i as usize) < self.n && (j as usize) < self.n {
                    let v = &mut self.light[j as usize * self.n + i as usize];
                    *v = (*v + lot.heat * w * dt * 5.0).min(1.6);
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init(n: usize, seed: u32, cars: usize) {
    CITY.set(City::new(n, seed, cars));
}
#[unsafe(no_mangle)]
pub extern "C" fn step(dt: f32, speed: f32) {
    CITY.get().step(dt, speed);
}
#[unsafe(no_mangle)]
pub extern "C" fn ignite(x: f32, z: f32, reach: f32) {
    CITY.get().ignite(x, z, reach);
}
#[unsafe(no_mangle)]
pub extern "C" fn lots() -> *const Lot {
    CITY.get().lots.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn count() -> usize {
    CITY.get().lots.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn done() -> u32 {
    CITY.get().done
}
#[unsafe(no_mangle)]
pub extern "C" fn working() -> usize {
    CITY.get().burning.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn cars() -> *const f32 {
    CITY.get().cars.as_ptr().cast()
}
#[unsafe(no_mangle)]
pub extern "C" fn light() -> *const f32 {
    CITY.get().light.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_first_case_nobody_changes() {
        let mut city = City::new(96, 3, 10);
        for _ in 0..200 {
            city.step(0.05, 3.0);
        }
        assert_eq!(city.done, 0);
    }

    #[test]
    fn one_building_is_enough_for_almost_all_the_city() {
        let mut city = City::new(96, 3, 10);
        city.ignite(3.0, 3.0, 2.0);
        for _ in 0..4000 {
            city.step(0.05, 3.0);
        }
        assert!(city.burning.is_empty());
        assert!(
            city.done as f32 > 0.95 * city.lots.len() as f32,
            "{}",
            city.done
        );
    }

    #[test]
    fn nobody_is_counted_twice() {
        let mut city = City::new(60, 9, 0);
        city.ignite(0.0, 0.0, 40.0);
        city.ignite(0.0, 0.0, 40.0);
        for _ in 0..200 {
            city.step(0.05, 5.0);
        }
        assert!(city.done as usize <= city.lots.len());
    }
}
