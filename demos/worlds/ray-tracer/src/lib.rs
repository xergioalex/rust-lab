//! Light that walks backwards: from the eye to the lamp.

use labkit::{Simulation, SplitMix64};
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec3(f32, f32, f32);

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f32) -> Vec3 {
        Vec3(self.0 * k, self.1 * k, self.2 * k)
    }
}
/// Color through color: a red glass keeps only the red.
impl Mul for Vec3 {
    type Output = Vec3;
    fn mul(self, o: Vec3) -> Vec3 {
        Vec3(self.0 * o.0, self.1 * o.1, self.2 * o.2)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        self * -1.0
    }
}
impl Vec3 {
    const BLACK: Vec3 = Vec3(0.0, 0.0, 0.0);
    fn dot(self, o: Vec3) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    fn cross(self, o: Vec3) -> Vec3 {
        Vec3(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    fn unit(self) -> Vec3 {
        self * (1.0 / self.dot(self).sqrt())
    }
    fn mirror(self, normal: Vec3) -> Vec3 {
        self - normal * (2.0 * self.dot(normal))
    }
}

#[derive(Clone, Copy)]
enum Material {
    /// Chalk: the light leaves in any direction.
    Matte(Vec3),
    /// Metal, with how rough it is.
    Metal(Vec3, f32),
    Glass,
    Lamp(Vec3),
}

struct Ball {
    center: Vec3,
    radius: f32,
    material: Material,
}

impl Ball {
    /// The distance to the first point of the ball in this direction.
    fn hit(&self, from: Vec3, toward: Vec3) -> Option<f32> {
        let gap = self.center - from;
        let half = gap.dot(toward);
        let inside = half * half - gap.dot(gap) + self.radius * self.radius;
        let root = (inside >= 0.0).then(|| inside.sqrt())?;
        [half - root, half + root].into_iter().find(|&t| t > 0.002)
    }
}

pub struct Studio {
    width: usize,
    height: usize,
    balls: Vec<Ball>,
    eye: Vec3,
    /// Right, up and forward of the camera.
    frame: [Vec3; 3],
    night: bool,
    light: Vec<Vec3>,
    /// The next pixel and how many times the picture was finished.
    cursor: usize,
    rounds: u32,
    dice: SplitMix64,
}

const PAINTS: [Vec3; 5] = [
    Vec3(0.85, 0.22, 0.08),
    Vec3(0.95, 0.62, 0.1),
    Vec3(0.05, 0.42, 0.42),
    Vec3(0.12, 0.2, 0.55),
    Vec3(0.75, 0.75, 0.7),
];

fn scene(dice: &mut SplitMix64, night: bool) -> Vec<Ball> {
    let ball = |x, y, z, radius, material| Ball {
        center: Vec3(x, y, z),
        radius,
        material,
    };
    let mut balls = vec![
        ball(
            0.0,
            -1000.0,
            0.0,
            1000.0,
            Material::Matte(Vec3(0.42, 0.4, 0.38)),
        ),
        ball(-2.1, 1.0, 0.0, 1.0, Material::Matte(Vec3(0.78, 0.25, 0.05))),
        ball(0.0, 1.0, 0.0, 1.0, Material::Glass),
        ball(
            2.1,
            1.0,
            0.0,
            1.0,
            Material::Metal(Vec3(0.86, 0.72, 0.55), 0.03),
        ),
    ];
    for i in 0..22 {
        let angle = i as f32 * 2.4;
        let away = 1.7 + (i as f32).sqrt() * 0.72;
        let radius = 0.16 + dice.next_f32() * 0.14;
        let (x, z) = (angle.cos() * away * 1.25, angle.sin() * away + 0.5);
        let center = Vec3(x, radius, z);
        let touches = |b: &Ball| {
            let gap = b.center - center;
            gap.dot(gap) < (b.radius + radius).powi(2)
        };
        let color = PAINTS[dice.below(PAINTS.len() as u32) as usize];
        let material = match i % 4 {
            0 if night => Material::Lamp(Vec3(24.0, 12.0, 5.0)),
            1 => Material::Metal(color * 0.4 + Vec3(0.6, 0.6, 0.6), 0.25),
            2 => Material::Glass,
            _ => Material::Matte(color),
        };
        if !balls[1..].iter().any(touches) {
            balls.push(Ball {
                center,
                radius,
                material,
            });
        }
    }
    balls
}

impl Studio {
    fn random_unit(&mut self) -> Vec3 {
        loop {
            let mut coordinate = || self.dice.next_f32() * 2.0 - 1.0;
            let v = Vec3(coordinate(), coordinate(), coordinate());
            if (0.001..1.0).contains(&v.dot(v)) {
                return v.unit();
            }
        }
    }

    fn sky(&self, toward: Vec3) -> Vec3 {
        let up = 0.5 * (toward.1 + 1.0);
        if self.night {
            return Vec3(0.09, 0.07, 0.13) * (1.0 - up) + Vec3(0.02, 0.03, 0.09) * up;
        }
        Vec3(1.0, 0.86, 0.7) * (1.0 - up) + Vec3(0.35, 0.55, 1.0) * up
    }

    /// Follows one ray until it reaches a light, gets lost or gets tired.
    fn follow(&mut self, mut from: Vec3, mut toward: Vec3) -> Vec3 {
        let mut left = Vec3(1.0, 1.0, 1.0);
        for _ in 0..8 {
            let nearest = self
                .balls
                .iter()
                .filter_map(|ball| Some((ball.hit(from, toward)?, ball)))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((distance, ball)) = nearest else {
                return left * self.sky(toward);
            };

            from = from + toward * distance;
            let outward = (from - ball.center) * (1.0 / ball.radius);
            let entering = toward.dot(outward) < 0.0;
            let normal = if entering { outward } else { -outward };
            match ball.material {
                Material::Lamp(color) => return left * color,
                Material::Matte(color) => {
                    left = left * color;
                    let scattered = normal + self.random_unit();
                    toward = if scattered.dot(scattered) < 1e-6 {
                        normal
                    } else {
                        scattered.unit()
                    };
                }
                Material::Metal(color, rough) => {
                    left = left * color;
                    toward = (toward.mirror(normal) + self.random_unit() * rough).unit();
                }
                Material::Glass => {
                    let ratio = if entering { 1.0 / 1.5 } else { 1.5 };
                    let cosine = (-toward).dot(normal).min(1.0);
                    let bent = 1.0 - ratio * ratio * (1.0 - cosine * cosine);
                    // At a low angle, glass is a mirror.
                    let shine = 0.04 + 0.96 * (1.0 - cosine).powi(5);
                    toward = if bent < 0.0 || self.dice.next_f32() < shine {
                        toward.mirror(normal)
                    } else {
                        (toward * ratio + normal * (ratio * cosine - bent.sqrt())).unit()
                    };
                }
            }
        }
        Vec3::BLACK
    }
}

impl Simulation for Studio {
    /// [seed, width, height, angle of the camera in degrees, night]
    fn start(config: &[f32]) -> Self {
        let &[seed, width, height, angle, night] = config else {
            panic!("the studio needs five numbers");
        };
        let mut dice = SplitMix64::new(seed as u64);
        let (width, height) = (
            (width as usize).clamp(8, 960),
            (height as usize).clamp(8, 600),
        );
        let turn = angle.to_radians();
        let eye = Vec3(turn.sin() * 8.0, 2.4, turn.cos() * 8.0);
        let forward = (Vec3(0.0, 0.75, 0.0) - eye).unit();
        let right = forward.cross(Vec3(0.0, 1.0, 0.0)).unit();
        Studio {
            width,
            height,
            balls: scene(&mut dice, night > 0.0),
            eye,
            frame: [right, right.cross(forward), forward],
            night: night > 0.0,
            light: vec![Vec3::BLACK; width * height],
            cursor: 0,
            rounds: 0,
            dice,
        }
    }

    /// [pixels]: how many to work on now. The picture improves with each round.
    fn step(&mut self, input: &[f32]) {
        let pixels = input
            .first()
            .map_or(0, |n| *n as usize)
            .min(self.light.len());
        for _ in 0..pixels {
            let x = (self.cursor % self.width) as f32 + self.dice.next_f32();
            let y = (self.cursor / self.width) as f32 + self.dice.next_f32();
            let (w, h) = (self.width as f32, self.height as f32);
            let [right, up, forward] = self.frame;
            let toward =
                forward + right * ((x - w / 2.0) / h * 0.72) + up * ((h / 2.0 - y) / h * 0.72);
            let color = self.follow(self.eye, toward.unit());
            self.light[self.cursor] = self.light[self.cursor] + color;
            self.cursor += 1;
            if self.cursor == self.light.len() {
                self.cursor = 0;
                self.rounds += 1;
            }
        }
    }

    fn draw(&self) -> Vec<u8> {
        let mut picture = vec![0; self.light.len() * 4];
        let pixels = picture.as_chunks_mut::<4>().0;
        for (i, (pixel, &light)) in pixels.iter_mut().zip(&self.light).enumerate() {
            let samples = self.rounds + u32::from(i < self.cursor);
            let Vec3(r, g, b) = light * (1.0 / samples.max(1) as f32);
            // Eyes see a half of the light as much more than a half.
            let screen = |c: f32| (c.min(1.0).sqrt() * 255.0) as u8;
            *pixel = [screen(r), screen(g), screen(b), 255];
        }
        picture
    }
}

labkit::simulation_demo!(Studio);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_finds_the_near_side_of_a_ball() {
        let ball = Ball {
            center: Vec3(0.0, 0.0, 5.0),
            radius: 1.0,
            material: Material::Glass,
        };
        assert_eq!(ball.hit(Vec3::BLACK, Vec3(0.0, 0.0, 1.0)), Some(4.0));
        assert_eq!(ball.hit(Vec3::BLACK, Vec3(0.0, 1.0, 0.0)), None);
        assert_eq!(
            ball.hit(Vec3(0.0, 0.0, 5.0), Vec3(0.0, 0.0, 1.0)),
            Some(1.0)
        );
    }

    #[test]
    fn small_steps_and_large_steps_give_the_same_picture() {
        let config = [4.0, 24.0, 16.0, 20.0, 1.0];
        let (mut small, mut large) = (Studio::start(&config), Studio::start(&config));
        (0..24).for_each(|_| small.step(&[32.0]));
        (0..2).for_each(|_| large.step(&[384.0]));
        assert_eq!(small.draw(), large.draw());
        assert!(small.light.iter().all(|c| c.dot(*c).is_finite()));
    }
}
