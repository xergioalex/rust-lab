//! The Mandelbrot set, two points at a time.

/// Two numbers that travel together. In WebAssembly they are one register and
/// one instruction; anywhere else, an ordinary pair.
#[cfg(target_arch = "wasm32")]
mod pair {
    use std::arch::wasm32::*;

    pub type Pair = v128;

    macro_rules! operation {
        ($name:ident, $real:ident) => {
            #[inline]
            #[target_feature(enable = "simd128")]
            pub fn $name(a: Pair, b: Pair) -> Pair {
                $real(a, b)
            }
        };
    }
    operation!(add, f64x2_add);
    operation!(sub, f64x2_sub);
    operation!(mul, f64x2_mul);

    #[inline]
    #[target_feature(enable = "simd128")]
    pub fn new(a: f64, b: f64) -> Pair {
        f64x2(a, b)
    }

    #[inline]
    #[target_feature(enable = "simd128")]
    pub fn get(pair: Pair) -> [f64; 2] {
        [f64x2_extract_lane::<0>(pair), f64x2_extract_lane::<1>(pair)]
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod pair {
    pub type Pair = [f64; 2];

    pub fn new(a: f64, b: f64) -> Pair {
        [a, b]
    }
    pub fn get(pair: Pair) -> [f64; 2] {
        pair
    }
    pub fn add(a: Pair, b: Pair) -> Pair {
        [a[0] + b[0], a[1] + b[1]]
    }
    pub fn sub(a: Pair, b: Pair) -> Pair {
        [a[0] - b[0], a[1] - b[1]]
    }
    pub fn mul(a: Pair, b: Pair) -> Pair {
        [a[0] * b[0], a[1] * b[1]]
    }
}

/// Far enough to know that a point never comes back.
const FAR: f64 = 256.0;

/// How long a point takes to escape, with a fraction for a smooth color.
fn finish(steps: u32, distance: f64) -> f64 {
    f64::from(steps) + 1.0 - (distance.ln() / FAR.ln()).log2()
}

fn one(x: f64, y: f64, most: u32) -> Option<f64> {
    let (mut a, mut b) = (0.0, 0.0);
    for steps in 0..most {
        let (aa, bb) = (a * a, b * b);
        if aa + bb > FAR {
            return Some(finish(steps, aa + bb));
        }
        b = 2.0 * a * b + y;
        a = aa - bb + x;
    }
    None
}

#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
fn two(x: [f64; 2], y: f64, most: u32) -> [Option<f64>; 2] {
    use pair::{add, get, mul, new, sub};
    let (x, y) = (new(x[0], x[1]), new(y, y));
    let (mut a, mut b) = (new(0.0, 0.0), new(0.0, 0.0));
    let mut answer = [None; 2];
    let mut left = 2;
    for steps in 0..most {
        let (aa, bb) = (mul(a, a), mul(b, b));
        for (slot, distance) in answer.iter_mut().zip(get(add(aa, bb))) {
            if slot.is_none() && distance > FAR {
                *slot = Some(finish(steps, distance));
                left -= 1;
            }
        }
        if left == 0 {
            break;
        }
        let ab = mul(a, b);
        b = add(add(ab, ab), y);
        a = add(sub(aa, bb), x);
    }
    answer
}

/// From night blue to fire.
fn color(time: Option<f64>) -> [u8; 4] {
    let Some(time) = time else {
        return [12, 7, 9, 255];
    };
    let t = time.max(0.0).sqrt() * 0.55;
    let wave = |shift: f64| (127.5 + 127.5 * (t + shift).cos()) as u8;
    [wave(3.6), wave(4.35), wave(5.3), 255]
}

/// Takes "width height x y span steps pairs|single" and returns the picture.
pub fn paint(input: &str) -> Option<Vec<u8>> {
    let words: Vec<&str> = input.split(' ').collect();
    let [width, height, x, y, span, most, way] = words[..] else {
        return None;
    };
    let width: usize = width.parse().ok().filter(|w| (2..=1600).contains(w))?;
    let height: usize = height.parse().ok().filter(|h| (1..=1200).contains(h))?;
    let (x, y): (f64, f64) = (x.parse().ok()?, y.parse().ok()?);
    let step = span.parse::<f64>().ok()? / width as f64;
    let most = most.parse::<u32>().ok()?.min(5000);

    let left = x - step * width as f64 / 2.0;
    let top = y - step * height as f64 / 2.0;
    let mut picture = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        let y = top + step * row as f64;
        let at = |column: usize| left + step * column as f64;
        if way == "single" {
            (0..width).for_each(|c| picture.extend(color(one(at(c), y, most))));
        } else {
            for c in (0..width).step_by(2) {
                let [a, b] = two([at(c), at(c + 1)], y, most);
                picture.extend(color(a));
                if c + 1 < width {
                    picture.extend(color(b));
                }
            }
        }
    }
    Some(picture)
}

labkit::bytes_demo!(|input: &[u8]| {
    paint(&String::from_utf8_lossy(input)).expect("a picture needs seven good numbers")
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_paint_the_same() {
        let ask = |way: &str| paint(&format!("61 40 -0.6 0.1 3 200 {way}")).unwrap();
        assert_eq!(ask("single"), ask("pairs"));
        assert_eq!(ask("pairs").len(), 61 * 40 * 4);
    }

    #[test]
    fn knows_who_escapes() {
        assert_eq!(one(0.0, 0.0, 500), None);
        assert_eq!(one(-1.0, 0.0, 500), None);
        assert!(one(1.0, 1.0, 500).unwrap() < 10.0);
    }

    #[test]
    fn refuses_giant_pictures() {
        assert_eq!(paint("99999 99999 0 0 3 100 pairs"), None);
    }
}
