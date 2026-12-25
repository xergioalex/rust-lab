//! Finds the shortest crossing by visiting every possible situation.

use std::collections::{HashMap, VecDeque};

const FARMER: u8 = 1;
const WOLF: u8 = 2;
const GOAT: u8 = 4;
const CABBAGE: u8 = 8;
const ALL: u8 = 15;

/// One bit for each traveler that already reached the far side.
type Side = u8;

pub struct Rules {
    dangers: Vec<u8>,
    seats: u32,
}

impl Rules {
    /// A side is safe if the farmer is there, or no dangerous pair is.
    fn safe(&self, far: Side) -> bool {
        [far, ALL & !far]
            .iter()
            .all(|side| side & FARMER != 0 || self.dangers.iter().all(|pair| side & pair != *pair))
    }

    fn moves(&self, far: Side) -> impl Iterator<Item = Side> {
        let here = if far & FARMER == 0 { ALL & !far } else { far };
        (0..=ALL)
            .filter(move |boat| {
                boat & FARMER != 0 && boat & !here == 0 && boat.count_ones() <= self.seats + 1
            })
            .map(move |boat| far ^ boat)
            .filter(|next| self.safe(*next))
    }

    /// Breadth first: the first time it reaches the end is the shortest way.
    pub fn solve(&self) -> (usize, Option<Vec<Side>>) {
        let mut came_from: HashMap<Side, Side> = HashMap::from([(0, 0)]);
        let mut queue = VecDeque::from([0]);
        while let Some(state) = queue.pop_front() {
            if state == ALL {
                let mut path = vec![ALL];
                while let Some(&last) = path.last().filter(|s| **s != 0) {
                    path.push(came_from[&last]);
                }
                path.reverse();
                return (came_from.len(), Some(path));
            }
            for next in self.moves(state) {
                came_from.entry(next).or_insert_with(|| {
                    queue.push_back(next);
                    state
                });
            }
        }
        (came_from.len(), None)
    }
}

/// Takes "1 wg gc": seats besides the farmer, then the pairs that cannot be
/// alone. Answers how many situations it saw, then the far side at each step.
pub fn cross(input: &str) -> String {
    let mut words = input.split(' ');
    let seats = words.next().and_then(|w| w.parse().ok()).unwrap_or(1);
    let dangers = words
        .filter_map(|word| match word {
            "wg" => Some(WOLF | GOAT),
            "gc" => Some(GOAT | CABBAGE),
            "wc" => Some(WOLF | CABBAGE),
            _ => None,
        })
        .collect();
    let (seen, path) = Rules { dangers, seats }.solve();
    match path {
        Some(path) => {
            let steps: Vec<String> = path.iter().map(Side::to_string).collect();
            format!("{seen}\n{}", steps.join(" "))
        }
        None => format!("{seen}\nimpossible"),
    }
}

labkit::text_demo!(cross);

#[cfg(test)]
mod tests {
    use super::*;

    fn crossings(input: &str) -> Option<usize> {
        let answer = cross(input);
        let path = answer.lines().nth(1).unwrap();
        (path != "impossible").then(|| path.split(' ').count() - 1)
    }

    #[test]
    fn the_classic_puzzle_takes_seven_crossings() {
        assert_eq!(crossings("1 wg gc"), Some(7));
    }

    #[test]
    fn more_seats_help_and_more_dangers_do_not() {
        assert_eq!(crossings("2 wg gc"), Some(3));
        assert_eq!(crossings("1 wg gc wc"), None);
        assert_eq!(crossings("3"), Some(1));
    }
}
