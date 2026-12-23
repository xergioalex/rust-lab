//! One sorting function for anything that knows how to compare itself.

use std::fmt::Display;

/// A playing card. Deriving `Ord` compares the rank first, then the suit.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Card {
    rank: u8,
    suit: Suit,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let suit = match self.suit {
            Suit::Clubs => '♣',
            Suit::Diamonds => '♦',
            Suit::Hearts => '♥',
            Suit::Spades => '♠',
        };
        write!(f, "{}{suit}", self.rank)
    }
}

/// Insertion sort. `T: Ord` is the only thing it asks of its elements, and it
/// tells `watch` about the list after each move.
pub fn sort<T: Ord>(items: &mut [T], mut watch: impl FnMut(&[T])) {
    for end in 1..items.len() {
        let mut i = end;
        while i > 0 && items[i - 1] > items[i] {
            items.swap(i - 1, i);
            watch(items);
            i -= 1;
        }
    }
}

fn show<T: Ord + Display>(mut items: Vec<T>) -> String {
    let line = |items: &[T]| items.iter().map(T::to_string).collect::<Vec<_>>().join(" ");
    let mut frames = vec![line(&items)];
    sort(&mut items, |now| frames.push(line(now)));
    frames.join("\n")
}

fn card(text: &str) -> Option<Card> {
    let suit = match text.chars().next_back()? {
        '♣' => Suit::Clubs,
        '♦' => Suit::Diamonds,
        '♥' => Suit::Hearts,
        '♠' => Suit::Spades,
        _ => return None,
    };
    let rank = text
        .trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()?;
    Some(Card { rank, suit })
}

/// The first word says the type; the answer has one line per move.
pub fn race(input: &str) -> String {
    let mut words = input.split_whitespace();
    match words.next() {
        Some("numbers") => show(words.flat_map(str::parse::<i32>).collect()),
        Some("words") => show(words.collect::<Vec<&str>>()),
        Some("cards") => show(words.filter_map(card).collect()),
        _ => String::new(),
    }
}

labkit::text_demo!(race);

#[cfg(test)]
mod tests {
    use super::*;

    fn last(input: &str) -> String {
        race(input).lines().last().unwrap().to_string()
    }

    #[test]
    fn sorts_three_types_with_one_function() {
        assert_eq!(last("numbers 10 9 -1"), "-1 9 10");
        assert_eq!(last("words pear fig apple"), "apple fig pear");
        assert_eq!(last("cards 9♠ 2♥ 9♣"), "2♥ 9♣ 9♠");
    }

    #[test]
    fn a_sorted_list_needs_no_moves() {
        assert_eq!(race("numbers 1 2 3").lines().count(), 1);
    }
}
