//! Things are born, somebody uses them, and one day nobody does. Who cleans, and when?
use common::{Global, Rng};

/// The world is this wide, whatever the shape of the screen, and `high` tall.
const WIDE: f32 = 100.0;
const CELL: f32 = 2.2;

#[derive(Clone, Copy)]
struct Thing {
    x: f32,
    y: f32,
    px: f32,
    py: f32,
    r: f32,
    /// How long somebody still needs it. Below zero, it is garbage.
    life: f32,
    color: f32,
}

struct Party {
    rng: Rng,
    high: f32,
    most: usize,
    things: Vec<Thing>,
    dust: Vec<[f32; 6]>,
    first: Vec<u32>,
    order: Vec<u32>,
    out: Vec<f32>,
    motes: Vec<f32>,
    garbage: usize,
    /// Where the vacuum is while everybody waits. Below zero, it is not working.
    sweep: f32,
    cleaned: u32,
    born: f32,
}

static PARTY: Global<Party> = Global::new();

impl Party {
    fn new(high: f32, most: usize, seed: u32) -> Self {
        Self {
            rng: Rng::new(seed),
            high,
            most,
            things: Vec::with_capacity(most),
            dust: vec![],
            first: vec![],
            order: vec![],
            out: vec![0.0; most * 5],
            motes: vec![0.0; 9000 * 4],
            garbage: 0,
            sweep: -1.0,
            cleaned: 0,
            born: 0.0,
        }
    }

    fn throw(&mut self, x: f32, y: f32, vx: f32, vy: f32) {
        if self.things.len() >= self.most {
            return;
        }
        let r = self.rng.range(0.45, 0.9);
        let (x, y) = (x + self.rng.normal() * 0.9, y + self.rng.normal() * 0.9);
        let (vx, vy) = (vx + self.rng.normal() * 0.09, vy + self.rng.normal() * 0.09);
        let life = self.rng.range(2.5, 6.0);
        let color = self.rng.unit();
        self.things.push(Thing {
            x,
            y,
            px: x - vx,
            py: y - vy,
            r,
            life,
            color,
        });
    }

    fn puff(&mut self, x: f32, y: f32, color: f32) {
        if self.dust.len() < 9000 {
            for _ in 0..5 {
                let (vx, vy) = (self.rng.normal() * 7.0, self.rng.normal() * 7.0);
                self.dust
                    .push([x, y, vx, vy, self.rng.range(0.3, 0.9), color]);
            }
        }
    }

    /// One step of the world. While the vacuum works, nothing else moves.
    fn step(&mut self, dt: f32, rate: f32, collector: bool, limit: f32, hand: [f32; 5]) {
        if self.sweep >= 0.0 {
            self.vacuum(dt);
        } else {
            self.live(dt, rate, collector, hand);
            if collector && self.garbage as f32 > limit * self.most as f32 {
                self.sweep = 0.0;
            }
        }
        for k in (0..self.dust.len()).rev() {
            let d = &mut self.dust[k];
            d[4] -= dt;
            d[0] += d[2] * dt;
            d[1] += d[3] * dt;
            if d[4] <= 0.0 {
                self.dust.swap_remove(k);
            }
        }
    }

    /// It passes over everything, also over what nobody has left, because it has to look.
    fn vacuum(&mut self, dt: f32) {
        self.sweep += dt * WIDE / 1.5;
        let edge = self.sweep;
        for k in (0..self.things.len()).rev() {
            let t = self.things[k];
            if t.life < 0.0 && t.x < edge {
                self.puff(t.x, t.y, 2.0);
                self.things.swap_remove(k);
                self.garbage -= 1;
                self.cleaned += 1;
            }
        }
        if edge > WIDE + 4.0 {
            self.sweep = -1.0;
        }
    }

    fn live(&mut self, dt: f32, rate: f32, collector: bool, hand: [f32; 5]) {
        self.born += rate * dt;
        while self.born >= 1.0 {
            self.born -= 1.0;
            let left = self.rng.unit() < 0.5;
            let x = if left { 9.0 } else { WIDE - 9.0 };
            let way = if left { 1.0 } else { -1.0 };
            let (a, b) = (self.rng.range(0.22, 0.62), self.rng.range(-0.62, -0.3));
            self.throw(x, self.high * 0.42, a * way, b);
        }
        let [hx, hy, hdx, hdy, down] = hand;
        if down > 0.0 {
            for _ in 0..8 {
                self.throw(hx, hy, hdx * 0.5, hdy * 0.5);
            }
        }
        for k in (0..self.things.len()).rev() {
            let t = &mut self.things[k];
            let before = t.life;
            t.life -= dt;
            if before >= 0.0 && t.life < 0.0 {
                if collector {
                    self.garbage += 1;
                } else {
                    // The owner leaves, and the thing leaves at that same moment.
                    let t = self.things.swap_remove(k);
                    self.puff(t.x, t.y, t.color);
                    self.cleaned += 1;
                }
            }
        }
        const ROUNDS: usize = 3;
        let gravity = 0.0125 / (ROUNDS * ROUNDS) as f32;
        for _ in 0..ROUNDS {
            for t in &mut self.things {
                let (vx, vy) = ((t.x - t.px).clamp(-0.6, 0.6), (t.y - t.py).clamp(-0.6, 0.6));
                t.px = t.x;
                t.py = t.y;
                t.x += vx * 0.998;
                t.y += vy * 0.998 + gravity;
                if down == 0.0 && hx > -50.0 {
                    let (dx, dy) = (t.x - hx, t.y - hy);
                    let far = (dx * dx + dy * dy).sqrt();
                    if far < 7.0 {
                        let k = (7.0 - far) / (far + 0.01) * 0.22;
                        t.x += dx * k;
                        t.y += dy * k;
                    }
                }
            }
            self.collide();
        }
    }

    fn collide(&mut self) {
        let gw = (WIDE / CELL) as usize + 2;
        let gh = (self.high / CELL) as usize + 12;
        let place = |t: &Thing| {
            let x = ((t.x / CELL).max(0.0) as usize).min(gw - 1);
            let y = ((t.y / CELL + 10.0).max(0.0) as usize).min(gh - 1);
            y * gw + x
        };
        self.first.clear();
        self.first.resize(gw * gh + 1, 0);
        for t in &self.things {
            self.first[place(t) + 1] += 1;
        }
        for k in 1..self.first.len() {
            self.first[k] += self.first[k - 1];
        }
        let mut free = self.first.clone();
        self.order.resize(self.things.len(), 0);
        for (k, t) in self.things.iter().enumerate() {
            let slot = &mut free[place(t)];
            self.order[*slot as usize] = k as u32;
            *slot += 1;
        }
        for y in 0..gh {
            for x in 0..gw {
                let own = y * gw + x;
                for i in self.first[own]..self.first[own + 1] {
                    let a = self.order[i as usize] as usize;
                    // Only half of the neighbors, so each pair meets once.
                    for (dx, dy) in [(0i32, 0usize), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                        let (nx, ny) = (x as i32 + dx, y + dy);
                        if nx < 0 || nx as usize >= gw || ny >= gh {
                            continue;
                        }
                        let cell = ny * gw + nx as usize;
                        let from = if cell == own { i + 1 } else { self.first[cell] };
                        for j in from..self.first[cell + 1] {
                            let b = self.order[j as usize] as usize;
                            let (p, q) = (self.things[a], self.things[b]);
                            let (ex, ey) = (q.x - p.x, q.y - p.y);
                            let need = p.r + q.r;
                            let far = ex * ex + ey * ey;
                            if far >= need * need || far < 1e-9 {
                                continue;
                            }
                            let far = far.sqrt();
                            let k = (need - far) / far * 0.42;
                            self.things[a].x -= ex * k;
                            self.things[a].y -= ey * k;
                            self.things[b].x += ex * k;
                            self.things[b].y += ey * k;
                        }
                    }
                }
            }
        }
        for t in &mut self.things {
            if t.y > self.high - t.r {
                t.y = self.high - t.r;
                t.px += (t.x - t.px) * 0.25;
            }
            t.x = t.x.clamp(t.r, WIDE - t.r);
        }
    }

    fn paint(&mut self) {
        for (out, t) in self.out.as_chunks_mut::<5>().0.iter_mut().zip(&self.things) {
            out.copy_from_slice(&[t.x, t.y, t.r, t.life, t.color]);
        }
        for (out, d) in self.motes.as_chunks_mut::<4>().0.iter_mut().zip(&self.dust) {
            out.copy_from_slice(&[d[0], d[1], d[4], d[5]]);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn init(high: f32, most: usize, seed: u32) {
    PARTY.set(Party::new(high, most, seed));
}
#[unsafe(no_mangle)]
pub extern "C" fn resize(high: f32) {
    PARTY.get().high = high;
}
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn step(
    dt: f32,
    rate: f32,
    collector: u32,
    limit: f32,
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    down: f32,
) {
    let party = PARTY.get();
    party.step(dt, rate, collector != 0, limit, [x, y, dx, dy, down]);
    party.paint();
}
#[unsafe(no_mangle)]
pub extern "C" fn things() -> *const f32 {
    PARTY.get().out.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn count() -> usize {
    PARTY.get().things.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn dust() -> *const f32 {
    PARTY.get().motes.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn motes() -> usize {
    PARTY.get().dust.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn garbage() -> usize {
    PARTY.get().garbage
}
#[unsafe(no_mangle)]
pub extern "C" fn cleaned() -> u32 {
    PARTY.get().cleaned
}
#[unsafe(no_mangle)]
pub extern "C" fn sweep() -> f32 {
    PARTY.get().sweep
}
/// When the visitor changes the cleaner, what was garbage leaves now.
#[unsafe(no_mangle)]
pub extern "C" fn change() {
    let party = PARTY.get();
    for k in (0..party.things.len()).rev() {
        if party.things[k].life < 0.0 {
            let t = party.things.swap_remove(k);
            party.puff(t.x, t.y, 2.0);
        }
    }
    party.garbage = 0;
    party.sweep = -1.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOBODY: [f32; 5] = [-99.0, 0.0, 0.0, 0.0, 0.0];

    #[test]
    fn with_owners_garbage_does_not_exist() {
        let mut party = Party::new(56.0, 3000, 2);
        for _ in 0..1500 {
            party.step(0.016, 300.0, false, 0.5, NOBODY);
            assert!(party.things.iter().all(|t| t.life >= 0.0));
            assert!(party.sweep < 0.0);
        }
        assert!(party.cleaned > 3000);
    }

    #[test]
    fn with_a_collector_it_grows_until_everything_stops() {
        let mut party = Party::new(56.0, 3000, 2);
        let mut stops = 0;
        for _ in 0..3000 {
            let before = party.sweep;
            party.step(0.016, 300.0, true, 0.4, NOBODY);
            stops += u32::from(before < 0.0 && party.sweep >= 0.0);
            let real = party.things.iter().filter(|t| t.life < 0.0).count();
            assert_eq!(real, party.garbage);
        }
        assert!(stops >= 1);
        assert!(party.cleaned > 1000);
    }

    #[test]
    fn the_floor_holds() {
        let mut party = Party::new(56.0, 2000, 2);
        for _ in 0..1200 {
            party.step(0.016, 400.0, true, 2.0, NOBODY);
        }
        assert!(
            party
                .things
                .iter()
                .all(|t| t.y <= 56.0 && t.x >= 0.0 && t.x <= WIDE)
        );
    }
}
