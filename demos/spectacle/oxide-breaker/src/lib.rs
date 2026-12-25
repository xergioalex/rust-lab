//! Oxide Breaker. The whole game lives here; the page only draws it.
//!
//! It advances 60 times per second of play, always in the same way. That is
//! why a seed and a list of inputs are enough to see a game again.

mod levels;

use labkit::{Simulation, SplitMix64};
use levels::{COLUMNS, LEVELS, ROWS};

const WIDTH: f32 = 480.0;
const HEIGHT: f32 = 600.0;
const PADDLE_Y: f32 = 560.0;
const RADIUS: f32 = 6.0;
const BRICK: (f32, f32) = (WIDTH / COLUMNS as f32, 20.0);
const TOP: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Brick {
    Rust,
    /// Needs this many hits.
    Iron(u8),
    /// Breaks and takes its neighbors with it.
    Unsafe,
    Wall,
}

impl Brick {
    fn read(letter: char) -> Option<Brick> {
        match letter {
            'r' => Some(Brick::Rust),
            'i' => Some(Brick::Iron(2)),
            'u' => Some(Brick::Unsafe),
            '#' => Some(Brick::Wall),
            _ => None,
        }
    }

    fn color(self) -> f32 {
        match self {
            Brick::Rust => 0.0,
            Brick::Iron(2) => 1.0,
            Brick::Iron(_) => 2.0,
            Brick::Unsafe => 3.0,
            Brick::Wall => 4.0,
        }
    }
}

/// What falls from some bricks.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gift {
    /// `Clone`: every ball becomes three.
    Clone,
    /// `Box`: a wider paddle for a while.
    Box,
    /// `Arc`: one more life.
    Arc,
    /// `sleep`: slower balls for a while.
    Sleep,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// The ball waits on the paddle.
    Ready,
    Playing,
    Over,
    Won,
}

#[derive(Clone, Copy)]
struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    color: f32,
}

/// How many times each thing has happened, so the page knows when to make noise.
#[derive(Default)]
struct Noises {
    bounces: u32,
    breaks: u32,
    blasts: u32,
    gifts: u32,
    losses: u32,
}

pub struct Game {
    phase: Phase,
    level: usize,
    score: u32,
    lives: u32,
    /// Bricks broken since the last touch of the paddle.
    combo: u32,
    paddle: f32,
    wide: u32,
    slow: u32,
    balls: Vec<Ball>,
    bricks: Vec<Option<Brick>>,
    gifts: Vec<(f32, f32, Gift)>,
    sparks: Vec<Spark>,
    noises: Noises,
    dice: SplitMix64,
}

fn build(level: usize) -> Vec<Option<Brick>> {
    let mut bricks: Vec<_> = LEVELS[level]
        .trim_start()
        .lines()
        .flat_map(|line| line.chars().map(Brick::read))
        .collect();
    bricks.resize(COLUMNS * ROWS, None);
    bricks
}

fn corner(place: usize) -> (f32, f32) {
    (
        (place % COLUMNS) as f32 * BRICK.0,
        TOP + (place / COLUMNS) as f32 * BRICK.1,
    )
}

impl Game {
    fn new(seed: u64) -> Self {
        Game {
            phase: Phase::Ready,
            level: 0,
            score: 0,
            lives: 3,
            combo: 0,
            paddle: WIDTH / 2.0,
            wide: 0,
            slow: 0,
            balls: Vec::new(),
            bricks: build(0),
            gifts: Vec::new(),
            sparks: Vec::new(),
            noises: Noises::default(),
            dice: SplitMix64::new(seed),
        }
    }

    fn half_paddle(&self) -> f32 {
        if self.wide > 0 { 62.0 } else { 40.0 }
    }

    fn speed(&self) -> f32 {
        let full = 5.0 + self.level as f32 * 0.35 + (self.combo.min(20) as f32) * 0.05;
        if self.slow > 0 { full * 0.6 } else { full }
    }

    /// The ball that arrives first, for a player that is not a person.
    fn autopilot(&mut self) -> f32 {
        let falling = self.balls.iter().filter(|b| b.vy > 0.0);
        let first = falling
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .or(self.balls.first());
        let Some(ball) = first.copied() else {
            return self.paddle;
        };
        let time = if ball.vy > 0.0 {
            (PADDLE_Y - ball.y) / ball.vy
        } else {
            0.0
        };
        // Bounces on the sides fold the way.
        let far = (ball.x + ball.vx * time - RADIUS).rem_euclid(2.0 * (WIDTH - 2.0 * RADIUS));
        let landing = RADIUS + far.min(2.0 * (WIDTH - 2.0 * RADIUS) - far);
        // It does not always hit with the same part, or it would repeat itself.
        landing + ((self.noises.bounces * 37 % 50) as f32 - 25.0)
    }

    fn launch(&mut self) {
        let turn = (self.dice.next_f32() - 0.5) * 0.9;
        let ball = Ball {
            x: self.paddle,
            y: PADDLE_Y - 14.0,
            vx: turn.sin(),
            vy: -turn.cos(),
        };
        self.balls = vec![ball];
        self.phase = Phase::Playing;
    }

    fn spark(&mut self, x: f32, y: f32, count: usize, color: f32) {
        for _ in 0..count.min(400usize.saturating_sub(self.sparks.len())) {
            let mut around = |size: f32| (self.dice.next_f32() - 0.5) * size;
            let (dx, dy, vx, vy) = (around(BRICK.0), around(BRICK.1), around(5.0), around(5.0));
            self.sparks.push(Spark {
                x: x + dx,
                y: y + dy,
                vx,
                vy: vy - 1.0,
                life: 1.0,
                color,
            });
        }
    }

    fn hit(&mut self, first: usize) {
        // A list, and not a function that calls itself: a chain can be long.
        let mut pending = vec![first];
        while let Some(place) = pending.pop() {
            let Some(brick) = self.bricks[place] else {
                continue;
            };
            let (x, y) = corner(place);
            let (x, y) = (x + BRICK.0 / 2.0, y + BRICK.1 / 2.0);
            match brick {
                Brick::Wall => {
                    self.noises.bounces += 1;
                    continue;
                }
                Brick::Iron(hits) if hits > 1 => {
                    self.bricks[place] = Some(Brick::Iron(hits - 1));
                    self.noises.bounces += 1;
                    self.spark(x, y, 3, brick.color());
                    continue;
                }
                Brick::Unsafe => {
                    let (column, row) = (place % COLUMNS, place / COLUMNS);
                    for r in row.saturating_sub(1)..(row + 2).min(ROWS) {
                        for c in column.saturating_sub(1)..(column + 2).min(COLUMNS) {
                            pending.push(r * COLUMNS + c);
                        }
                    }
                    self.noises.blasts += 1;
                    self.spark(x, y, 26, brick.color());
                }
                Brick::Rust | Brick::Iron(_) => self.spark(x, y, 9, brick.color()),
            }
            self.bricks[place] = None;
            self.noises.breaks += 1;
            self.combo += 1;
            self.score += 10 * self.combo.min(20);
            if self.dice.below(9) == 0 {
                let gift = match self.dice.below(8) {
                    0..3 => Gift::Clone,
                    3..5 => Gift::Box,
                    5..7 => Gift::Sleep,
                    _ => Gift::Arc,
                };
                self.gifts.push((x, y, gift));
            }
        }
    }

    /// Moves a ball a little and gives the brick it touched.
    fn fly(&self, ball: &mut Ball, distance: f32) -> Option<usize> {
        ball.x += ball.vx * distance;
        ball.y += ball.vy * distance;
        if ball.x < RADIUS || ball.x > WIDTH - RADIUS {
            ball.x = ball.x.clamp(RADIUS, WIDTH - RADIUS);
            ball.vx = -ball.vx;
        }
        if ball.y < RADIUS {
            ball.y = RADIUS;
            ball.vy = ball.vy.abs();
        }
        let (mut nearest, mut touched) = (RADIUS * RADIUS, None);
        for (place, _) in self.bricks.iter().enumerate().filter(|(_, b)| b.is_some()) {
            let (x, y) = corner(place);
            let (dx, dy) = (
                ball.x - ball.x.clamp(x, x + BRICK.0),
                ball.y - ball.y.clamp(y, y + BRICK.1),
            );
            if dx * dx + dy * dy < nearest {
                (nearest, touched) = (dx * dx + dy * dy, Some((place, dx, dy)));
            }
        }
        let (place, dx, dy) = touched?;
        // Leaves by the side it came from.
        if dx.abs() > dy.abs() {
            ball.vx = ball.vx.abs().copysign(dx);
        } else if dy != 0.0 {
            ball.vy = ball.vy.abs().copysign(dy);
        } else {
            ball.vy = -ball.vy;
        }
        Some(place)
    }

    fn move_balls(&mut self) {
        let distance = self.speed() / 2.0;
        for mut ball in std::mem::take(&mut self.balls) {
            for _ in 0..2 {
                if let Some(place) = self.fly(&mut ball, distance) {
                    self.hit(place);
                }
                let half = self.half_paddle();
                let over = (ball.x - self.paddle).abs() < half + RADIUS;
                if ball.vy > 0.0 && over && (PADDLE_Y - RADIUS..PADDLE_Y + 8.0).contains(&ball.y) {
                    // The place of the hit decides the angle, up to 60 degrees.
                    let turn = ((ball.x - self.paddle) / half).clamp(-1.0, 1.0) * 1.05;
                    (ball.vx, ball.vy) = (turn.sin(), -turn.cos());
                    self.combo = 0;
                    self.noises.bounces += 1;
                }
            }
            // A ball that flies flat would never come back.
            if ball.vy.abs() < 0.12 {
                ball.vy = 0.12f32.copysign(ball.vy);
            }
            if ball.y < HEIGHT + 20.0 {
                self.balls.push(ball);
            }
        }
    }

    fn receive(&mut self, gift: Gift) {
        self.noises.gifts += 1;
        self.score += 50;
        match gift {
            Gift::Clone => {
                let copies: Vec<Ball> = self
                    .balls
                    .iter()
                    .flat_map(|ball| {
                        [-0.35f32, 0.35].map(|turn| {
                            let (sin, cos) = turn.sin_cos();
                            let vx = ball.vx * cos - ball.vy * sin;
                            Ball {
                                vx,
                                vy: ball.vx * sin + ball.vy * cos,
                                ..*ball
                            }
                        })
                    })
                    .collect();
                self.balls.extend(copies);
                self.balls.truncate(24);
            }
            Gift::Box => self.wide = 900,
            Gift::Arc => self.lives = (self.lives + 1).min(9),
            Gift::Sleep => self.slow = 480,
        }
    }

    fn finish_level(&mut self) {
        self.score += 500;
        self.balls.clear();
        self.gifts.clear();
        (self.wide, self.slow, self.combo) = (0, 0, 0);
        if self.level + 1 == LEVELS.len() {
            self.phase = Phase::Won;
        } else {
            self.level += 1;
            self.bricks = build(self.level);
            self.phase = Phase::Ready;
        }
    }
}

impl Simulation for Game {
    /// [seed, first level]
    fn start(config: &[f32]) -> Self {
        let mut game = Game::new(config.first().map_or(1, |s| *s as u64));
        game.level = config
            .get(1)
            .map_or(0, |l| *l as usize)
            .min(LEVELS.len() - 1);
        game.bricks = build(game.level);
        game
    }

    /// [place of the hand from 0 to 1, launch, autopilot]
    fn step(&mut self, input: &[f32]) {
        let &[hand, launch, auto] = input else { return };
        for spark in &mut self.sparks {
            (spark.x, spark.y) = (spark.x + spark.vx, spark.y + spark.vy);
            spark.vy += 0.12;
            spark.life -= 0.025;
        }
        self.sparks.retain(|spark| spark.life > 0.0);
        if matches!(self.phase, Phase::Over | Phase::Won) {
            return;
        }

        let half = self.half_paddle();
        let wanted = if auto > 0.0 {
            self.autopilot()
        } else {
            hand * WIDTH
        };
        self.paddle += (wanted.clamp(half, WIDTH - half) - self.paddle).clamp(-14.0, 14.0);
        self.wide = self.wide.saturating_sub(1);
        self.slow = self.slow.saturating_sub(1);

        if self.phase == Phase::Ready {
            if launch > 0.0 || auto > 0.0 {
                self.launch();
            }
            return;
        }
        self.move_balls();

        for (x, y, gift) in std::mem::take(&mut self.gifts) {
            let y = y + 2.0;
            let caught = (x - self.paddle).abs() < half + 12.0
                && (PADDLE_Y - 8.0..PADDLE_Y + 14.0).contains(&y);
            if caught {
                self.receive(gift);
            } else if y < HEIGHT + 20.0 {
                self.gifts.push((x, y, gift));
            }
        }

        if self
            .bricks
            .iter()
            .flatten()
            .all(|brick| *brick == Brick::Wall)
        {
            self.finish_level();
        } else if self.balls.is_empty() {
            self.noises.losses += 1;
            self.lives -= 1;
            self.combo = 0;
            self.gifts.clear();
            self.phase = if self.lives == 0 {
                Phase::Over
            } else {
                Phase::Ready
            };
        }
    }

    /// A list of 32-bit numbers: 18 for the state, and then the balls (x, y),
    /// the bricks (x, y, color), the gifts (x, y, kind) and the sparks
    /// (x, y, life, color).
    fn draw(&self) -> Vec<u8> {
        let noises = &self.noises;
        let mut numbers = vec![
            self.phase as u8 as f32,
            self.level as f32,
            self.score as f32,
            self.lives as f32,
            self.combo as f32,
            self.paddle,
            self.half_paddle(),
            f32::from(self.slow > 0),
            noises.bounces as f32,
            noises.breaks as f32,
            noises.blasts as f32,
            noises.gifts as f32,
            noises.losses as f32,
            self.balls.len() as f32,
            self.bricks.iter().flatten().count() as f32,
            self.gifts.len() as f32,
            self.sparks.len() as f32,
            LEVELS.len() as f32,
        ];
        numbers.extend(self.balls.iter().flat_map(|b| [b.x, b.y]));
        numbers.extend(
            self.bricks
                .iter()
                .enumerate()
                .filter_map(|(i, b)| Some((i, (*b)?)))
                .flat_map(|(place, brick)| {
                    let (x, y) = corner(place);
                    [x, y, brick.color()]
                }),
        );
        numbers.extend(
            self.gifts
                .iter()
                .flat_map(|&(x, y, gift)| [x, y, gift as u8 as f32]),
        );
        numbers.extend(self.sparks.iter().flat_map(|s| [s.x, s.y, s.life, s.color]));
        numbers.into_iter().flat_map(f32::to_le_bytes).collect()
    }
}

labkit::simulation_demo!(Game);

#[cfg(test)]
mod tests {
    use super::*;

    const AUTO: [f32; 3] = [0.5, 1.0, 1.0];

    fn play(seed: f32, steps: usize) -> Game {
        let mut game = Game::start(&[seed, 0.0]);
        (0..steps).for_each(|_| game.step(&AUTO));
        game
    }

    #[test]
    fn the_same_inputs_give_the_same_game() {
        assert_eq!(play(5.0, 4000).draw(), play(5.0, 4000).draw());
        assert_ne!(play(5.0, 4000).draw(), play(6.0, 4000).draw());
    }

    #[test]
    fn every_level_can_be_finished() {
        for level in 0..LEVELS.len() {
            let finished = (1..30).any(|seed| {
                let mut game = Game::start(&[seed as f32, level as f32]);
                (0..20_000).any(|_| {
                    game.step(&AUTO);
                    game.level > level || game.phase == Phase::Won
                })
            });
            assert!(finished, "level {level}");
        }
    }

    #[test]
    fn the_levels_are_well_written() {
        for level in LEVELS {
            assert!(level.trim_start().lines().all(|line| line.len() == COLUMNS));
            assert!(level.trim_start().lines().count() <= ROWS);
        }
    }

    #[test]
    fn a_blast_takes_the_neighbors_and_respects_the_walls() {
        let mut game = Game::new(1);
        game.bricks.fill(Some(Brick::Rust));
        game.bricks[COLUMNS + 1] = Some(Brick::Unsafe);
        game.bricks[0] = Some(Brick::Wall);
        game.hit(COLUMNS + 1);
        assert_eq!(game.bricks.iter().filter(|b| b.is_none()).count(), 8);
        assert_eq!(game.bricks[0], Some(Brick::Wall));
    }

    #[test]
    fn without_a_player_the_game_ends() {
        let mut game = Game::start(&[1.0, 0.0]);
        (0..9000).for_each(|_| game.step(&[0.0, 1.0, 0.0]));
        assert_eq!((game.phase, game.lives), (Phase::Over, 0));
    }
}
