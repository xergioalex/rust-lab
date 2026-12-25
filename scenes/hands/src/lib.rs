//! Thousands of workers build one word. All of them read the same number to know what is next.
use common::{Global, Rng};

#[derive(Clone, Copy)]
struct Hand {
    /// Where the trip starts and ends, and how much of it is done.
    from: [f32; 2],
    to: [f32; 2],
    t: f32,
    pace: f32,
    bend: f32,
    slot: u32,
    /// Going with a block, coming back, or looking at the board with a number in the head.
    state: State,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Carry,
    Return,
    Read,
    /// It read the number, and did not write yet.
    Think,
    Free,
}

struct Site {
    rng: Rng,
    /// Places of the word, in the order in which they are given.
    slots: Vec<[f32; 2]>,
    blocks: Vec<u8>,
    light: Vec<f32>,
    /// The number on the board: the next place without a block.
    next: u32,
    /// What everybody believes that is done.
    placed: u32,
    hands: Vec<Hand>,
    out: Vec<f32>,
    walls: Vec<f32>,
    pub filled: u32,
    pub twice: u32,
    /// Part of a turn that was not used, and how many read the board.
    saved: f32,
    visits: u32,
    /// The numbers in the heads: who, what it read, and in which turn it writes.
    heads: Vec<(u32, u32, u32)>,
}

static SITE: Global<Site> = Global::new();

const DOORS: usize = 10;
fn door(k: usize) -> [f32; 2] {
    let a = std::f32::consts::TAU * (k as f32 + 0.5) / DOORS as f32;
    [a.cos() * 1.75, a.sin() * 1.05]
}

/// A place in the crowd that waits at a door.
fn line(rng: &mut Rng, k: usize) -> [f32; 2] {
    let [x, z] = door(k % DOORS);
    let (a, r) = (
        rng.range(0.0, std::f32::consts::TAU),
        0.05 + 0.2 * rng.unit(),
    );
    [x + a.cos() * r, z + a.sin() * r]
}

impl Site {
    fn new(mask: &[u8], wide: usize, count: usize, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let high = mask.len() / wide.max(1);
        let mut slots: Vec<[f32; 2]> = (0..mask.len())
            .filter(|&k| mask[k] > 110)
            .map(|k| {
                let x = ((k % wide) as f32 + 0.5) / wide as f32 - 0.5;
                let y = ((k / wide) as f32 + 0.5 - high as f32 / 2.0) / wide as f32;
                [x * 2.4, y * 2.4]
            })
            .collect();
        for k in (1..slots.len()).rev() {
            slots.swap(k, rng.next() as usize % (k + 1));
        }
        let hands = (0..count)
            .map(|k| {
                let at = line(&mut rng, k);
                Hand {
                    from: at,
                    to: at,
                    t: 0.0,
                    pace: rng.range(0.55, 1.1),
                    bend: rng.normal() * 0.16,
                    slot: 0,
                    state: State::Read,
                }
            })
            .collect();
        let n = slots.len();
        Self {
            rng,
            slots,
            blocks: vec![0; n],
            light: vec![0.0; n],
            next: 0,
            placed: 0,
            hands,
            out: vec![0.0; count * 4],
            walls: vec![0.0; n * 4],
            filled: 0,
            twice: 0,
            saved: 0.0,
            visits: 0,
            heads: vec![],
        }
    }

    /// With `owned`, to look at the board and to change it is one single action.
    fn step(&mut self, dt: f32, speed: f32, owned: bool) {
        let total = self.slots.len() as u32;
        let mut budget = self.saved + dt * speed * total as f32 / 5.0;
        let slots = &self.slots;
        let take = |hand: &mut Hand, slot: u32| {
            hand.slot = slot;
            hand.t = 0.0;
            hand.to = slots[slot as usize];
            hand.state = State::Carry;
        };
        // Each step begins with somebody else, so nobody is always the first.
        let count = self.hands.len();
        let turn = self.rng.next() as usize % count.max(1);
        for index in 0..count {
            let k = (index + turn) % count;
            let mut hand = self.hands[k];
            match hand.state {
                State::Read if self.placed >= total => hand.state = State::Free,
                State::Think if self.placed >= total => hand.state = State::Free,
                State::Read => {
                    // The board attends some of them on each step, and the others wait.
                    if budget < 1.0 || self.rng.unit() < 0.7 {
                        // Still in the line.
                    } else if owned {
                        if self.next < total {
                            budget -= 1.0;
                            take(&mut hand, self.next);
                            self.next += 1;
                        }
                    } else {
                        // First it reads the number…
                        budget -= 1.0;
                        self.visits += 1;
                        let seen = self.next.min(total - 1);
                        // Many write at once. Some get distracted while others pass.
                        let late = self.rng.next() % 12;
                        let turns = if late < 6 { late } else { 0 };
                        hand.state = State::Think;
                        self.heads.push((k as u32, seen, self.visits + turns));
                    }
                }
                State::Think => {}
                State::Carry => {
                    hand.t += dt * speed * hand.pace;
                    if hand.t >= 1.0 {
                        let slot = hand.slot as usize;
                        self.placed += 1;
                        if self.blocks[slot] == 0 {
                            self.filled += 1;
                        } else {
                            self.twice += 1;
                        }
                        self.blocks[slot] = self.blocks[slot].saturating_add(1);
                        self.light[slot] = 1.0;
                        hand.from = hand.to;
                        hand.to = line(&mut self.rng, k);
                        hand.t = 0.0;
                        hand.state = State::Return;
                    }
                }
                State::Return => {
                    hand.t += dt * speed * hand.pace * 1.3;
                    if hand.t >= 1.0 {
                        hand.from = hand.to;
                        hand.t = 0.0;
                        hand.state = State::Read;
                    }
                }
                State::Free => {
                    hand.t += dt * 0.3;
                    if hand.t >= 1.0 {
                        hand.from = hand.to;
                        let a = self.rng.range(0.0, std::f32::consts::TAU);
                        let r = self.rng.range(1.0, 1.7);
                        hand.to = [a.cos() * r * 1.1, a.sin() * r * 0.75];
                        hand.t = 0.0;
                    }
                }
            }
            self.hands[k] = hand;
            // …and later it writes the next one, without looking again.
            let mut head = 0;
            while head < self.heads.len() {
                let (who, seen, turns) = self.heads[head];
                if self.visits >= turns {
                    self.next = seen + 1;
                    take(&mut self.hands[who as usize], seen);
                    self.heads.swap_remove(head);
                } else {
                    head += 1;
                }
            }
            let hand = self.hands[k];
            // The path bends, and it goes up in the middle.
            let u = hand.t.clamp(0.0, 1.0);
            let s = u * u * (3.0 - 2.0 * u);
            let (dx, dz) = (hand.to[0] - hand.from[0], hand.to[1] - hand.from[1]);
            let side = (u * std::f32::consts::PI).sin();
            let out = &mut self.out[k * 4..k * 4 + 4];
            out[0] = hand.from[0] + dx * s - dz * side * hand.bend;
            out[1] = side * (0.10 + hand.bend.abs() * 0.5) + 0.012;
            out[2] = hand.from[1] + dz * s + dx * side * hand.bend;
            out[3] = if hand.state == State::Carry { 1.0 } else { 0.0 };
        }
        self.saved = budget.min(1.0);
        for (k, slot) in self.slots.iter().enumerate() {
            self.light[k] *= 1.0 - (dt * 1.5).min(0.9);
            let wall = &mut self.walls[k * 4..k * 4 + 4];
            wall[0] = slot[0];
            wall[1] = slot[1];
            wall[2] = f32::from(self.blocks[k]);
            wall[3] = self.light[k];
        }
    }
}

/// The page writes the word here before `init`.
static MASK: Global<Vec<u8>> = Global::new();

#[unsafe(no_mangle)]
pub extern "C" fn mask(size: usize) -> *mut u8 {
    MASK.set(vec![0; size]);
    MASK.get().as_mut_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn init(wide: usize, count: usize, seed: u32) {
    SITE.set(Site::new(MASK.get(), wide, count, seed));
}
#[unsafe(no_mangle)]
pub extern "C" fn step(dt: f32, speed: f32, owned: u32) {
    SITE.get().step(dt, speed, owned != 0);
}
#[unsafe(no_mangle)]
pub extern "C" fn hands() -> *const f32 {
    SITE.get().out.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn walls() -> *const f32 {
    SITE.get().walls.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn total() -> usize {
    SITE.get().slots.len()
}
#[unsafe(no_mangle)]
pub extern "C" fn placed() -> u32 {
    SITE.get().placed
}
#[unsafe(no_mangle)]
pub extern "C" fn filled() -> u32 {
    SITE.get().filled
}
#[unsafe(no_mangle)]
pub extern "C" fn twice() -> u32 {
    SITE.get().twice
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(owned: bool) -> Site {
        let mut site = Site::new(&[255; 60 * 40], 60, 1500, 5);
        for _ in 0..8000 {
            site.step(0.016, 2.0, owned);
        }
        site
    }

    #[test]
    fn with_one_owner_every_place_gets_exactly_one_block() {
        let site = run(true);
        assert_eq!(site.filled, 2400);
        assert_eq!(site.twice, 0);
        assert_eq!(site.placed, 2400);
    }

    #[test]
    fn without_it_the_counter_says_done_and_the_word_has_holes() {
        let site = run(false);
        assert!(site.placed >= 2400);
        assert!(site.filled < 2100 && site.filled > 700, "{}", site.filled);
        assert!(site.twice > 300);
    }
}
