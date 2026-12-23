//! The same question asked twice: with a chain of steps and with a loop.

/// Reads like the question: of the numbers up to `last`, keep the multiples of
/// `step`, square them, add them.
pub fn chain(last: u64, step: u64) -> u64 {
    (1..=last)
        .filter(|n| n.is_multiple_of(step))
        .map(|n| n * n)
        .fold(0, u64::wrapping_add)
}

/// The same work, written by hand.
pub fn by_hand(last: u64, step: u64) -> u64 {
    let mut sum = 0u64;
    let mut n = 1;
    while n <= last {
        if n.is_multiple_of(step) {
            sum = sum.wrapping_add(n * n);
        }
        n += 1;
    }
    sum
}

/// Takes "chain 1000 3" or "loop 1000 3".
pub fn answer(input: &str) -> String {
    let mut parts = input.split(' ');
    let way = parts.next();
    let mut number = || parts.next()?.parse::<u64>().ok();
    let (Some(last), Some(step)) = (number(), number()) else {
        return "I need two numbers".to_string();
    };
    // Keeps this small enough for a page, and `n * n` far from its limit.
    let last = last.min(100_000_000);
    match way {
        Some("chain") => chain(last, step).to_string(),
        Some("loop") => by_hand(last, step).to_string(),
        _ => "Say chain or loop".to_string(),
    }
}

labkit::text_demo!(answer);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_agree() {
        assert_eq!(chain(10, 5), 125);
        for (last, step) in [(0, 1), (1, 1), (1000, 3), (4096, 7)] {
            assert_eq!(chain(last, step), by_hand(last, step));
        }
    }
}
