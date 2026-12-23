//! A tiny property tester: break a function with random lists, then look for
//! the smallest list that still breaks it.

use labkit::SplitMix64;

type Sorter = fn(&[u32]) -> Vec<u32>;

/// Bug: a set forgets that a number can appear twice.
fn sort_with_set(list: &[u32]) -> Vec<u32> {
    list.iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Bug: stops one step too early.
fn sort_almost(list: &[u32]) -> Vec<u32> {
    let mut list = list.to_vec();
    let end = list.len().saturating_sub(1);
    list[..end].sort();
    list
}

/// Bug: compares the numbers as words, so "100" comes before "20".
fn sort_as_text(list: &[u32]) -> Vec<u32> {
    let mut list = list.to_vec();
    list.sort_by_key(u32::to_string);
    list
}

fn sort_well(list: &[u32]) -> Vec<u32> {
    let mut list = list.to_vec();
    list.sort();
    list
}

/// The property: same length, and each number is not smaller than the last.
fn holds(sort: Sorter, list: &[u32]) -> bool {
    let sorted = sort(list);
    sorted.len() == list.len() && sorted.is_sorted()
}

/// Simpler versions of a list: without a piece, then with a smaller number.
fn simpler(list: &[u32]) -> Vec<Vec<u32>> {
    let mut candidates = Vec::new();
    let mut piece = list.len();
    while piece > 0 {
        for start in (0..=list.len() - piece).step_by(piece) {
            candidates.push([&list[..start], &list[start + piece..]].concat());
        }
        piece /= 2;
    }
    for (i, &value) in list.iter().enumerate() {
        for smaller in [0, value / 2, value.saturating_sub(1)] {
            if smaller < value {
                let mut copy = list.to_vec();
                copy[i] = smaller;
                candidates.push(copy);
            }
        }
    }
    candidates
}

/// Takes "set 7": the bug and the seed. Answers how many lists it tried, then
/// every list that still fails, each one simpler than the last.
pub fn hunt(input: &str) -> String {
    let (bug, seed) = input.split_once(' ').unwrap_or((input, "1"));
    let sort: Sorter = match bug {
        "set" => sort_with_set,
        "almost" => sort_almost,
        "text" => sort_as_text,
        _ => sort_well,
    };
    let mut random = SplitMix64::new(seed.parse().unwrap_or(1));
    const TRIES: usize = 1000;
    for tried in 1..=TRIES {
        let length = random.below(30);
        let mut list: Vec<u32> = (0..length).map(|_| random.below(200)).collect();
        if holds(sort, &list) {
            continue;
        }
        let mut steps = vec![format!("{list:?}")];
        while let Some(next) = simpler(&list).into_iter().find(|c| !holds(sort, c)) {
            list = next;
            steps.push(format!("{list:?}"));
        }
        return format!("{tried}\n{}", steps.join("\n"));
    }
    format!("{TRIES}")
}

labkit::text_demo!(hunt);

#[cfg(test)]
mod tests {
    use super::*;

    fn smallest(input: &str) -> String {
        hunt(input).lines().last().unwrap().to_string()
    }

    #[test]
    fn a_wrong_last_place_always_shrinks_to_one_and_zero() {
        for seed in 1..20 {
            assert_eq!(smallest(&format!("almost {seed}")), "[1, 0]");
        }
    }

    /// It changes one number at a time, so two equal numbers cannot get smaller
    /// together: it stops at a pair such as [88, 88] and never sees [0, 0].
    #[test]
    fn a_shrinker_can_get_stuck() {
        let pair = smallest("set 1");
        let numbers: Vec<&str> = pair.trim_matches(['[', ']']).split(", ").collect();
        assert_eq!(numbers.len(), 2);
        assert_eq!(numbers[0], numbers[1]);
    }

    #[test]
    fn a_good_sort_survives() {
        assert_eq!(hunt("good 1"), "1000");
    }

    #[test]
    fn the_result_cannot_be_simpler() {
        let list: Vec<u32> = smallest("text 3")
            .trim_matches(['[', ']'])
            .split(", ")
            .map(|n| n.parse().unwrap())
            .collect();
        assert!(!holds(sort_as_text, &list));
        assert!(simpler(&list).iter().all(|c| holds(sort_as_text, c)));
    }
}
