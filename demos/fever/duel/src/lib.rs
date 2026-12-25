//! The Rust corner of the duel. The JavaScript corner is in `site/src/demos/fever/duel/rivals.ts`,
//! and both must give the same answer.

/// Planets of invented weights that attract each other. Pure arithmetic.
fn planets(steps: usize) -> String {
    const COUNT: usize = 5;
    let mut place = [[0.0f64; 3]; COUNT];
    let mut speed = [[0.0f64; 3]; COUNT];
    let mass = [40.0, 0.04, 0.012, 0.0017, 0.002];
    for i in 1..COUNT {
        let far = i as f64 * 6.0;
        place[i] = [far, far / 10.0, far / 20.0];
        speed[i] = [0.0, (40.0 / far).sqrt(), 0.0];
    }
    for _ in 0..steps {
        for i in 0..COUNT {
            for j in i + 1..COUNT {
                let d: [f64; 3] = std::array::from_fn(|k| place[i][k] - place[j][k]);
                let square = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                let pull = 0.001 / (square * square.sqrt());
                let (mi, mj) = (mass[i] * pull, mass[j] * pull);
                for k in 0..3 {
                    speed[i][k] -= d[k] * mj;
                    speed[j][k] += d[k] * mi;
                }
            }
        }
        for i in 0..COUNT {
            for k in 0..3 {
                place[i][k] += 0.001 * speed[i][k];
            }
        }
    }
    format!("{:.6}", place[1][0])
}

/// How many primes there are below a number.
fn primes(limit: usize) -> String {
    let mut crossed = vec![false; limit.max(2)];
    let mut count = 0;
    for n in 2..limit {
        if !crossed[n] {
            count += 1;
            // In WebAssembly a `usize` has 32 bits, and a large `n * n` does not fit.
            let first = n.checked_mul(n).unwrap_or(limit);
            for multiple in (first..limit).step_by(n) {
                crossed[multiple] = true;
            }
        }
    }
    count.to_string()
}

/// Sorts numbers and gives a few of them.
fn sort(count: usize) -> String {
    // Small dice, equally cheap in both languages, so the race is the sorting.
    let mut dice = 7u32;
    let mut numbers = Vec::with_capacity(count);
    for _ in 0..count {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        numbers.push(dice);
    }
    numbers.sort_unstable();
    let at = |part: usize| {
        numbers
            .get(count * part / 4)
            .copied()
            .unwrap_or(0)
            .to_string()
    };
    [at(1), at(2), at(3)].join(" ")
}

/// Letters in capitals. The work is tiny: what costs is to bring the text here
/// and to take it back.
fn capitals(text: &str) -> String {
    text.to_uppercase()
}

labkit::text_demo!(|input: &str| {
    let (name, rest) = input.split_once(' ').unwrap_or((input, ""));
    let size = || rest.parse().unwrap_or(0);
    match name {
        "planets" => planets(size()),
        "primes" => primes(size()),
        "sort" => sort(size()),
        "capitals" => capitals(rest),
        _ => "Unknown round".to_string(),
    }
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_answers() {
        assert_eq!(primes(100), "25");
        assert_eq!(primes(1_000_000), "78498");
        assert_eq!(capitals("ñandú ß"), "ÑANDÚ SS");
    }

    #[test]
    fn sorted_numbers_go_up() {
        let answer = sort(10_000);
        let parts: Vec<u32> = answer.split(' ').map(|n| n.parse().unwrap()).collect();
        assert!(parts.is_sorted() && parts.len() == 3);
    }

    #[test]
    fn a_planet_goes_around_and_stays() {
        let x: f64 = planets(100_000).parse().unwrap();
        assert!(x.abs() < 12.0, "{x}");
    }
}
