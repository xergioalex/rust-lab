//! 05_borrowing — references, &mut, the borrow rules, slices.
//!
//! Run me:  cargo run --bin 05_borrowing

#![allow(dead_code)]
fn main() {
    let mut s = String::from("hello");

    // --- Immutable borrows -------------------------------------------------
    // `&s` creates a shared reference: a *view* that may read but not
    // change. Any number of immutable borrows may coexist.
    let r1 = &s;
    let r2 = &s;
    println!("two immutable borrows: {r1} {r2}");
    // s.push_str("!"); // compile error while r1/r2 are alive: cannot mutate
    //                   // through an immutable borrow

    // --- Mutable borrow -----------------------------------------------------
    // Exactly ONE mutable borrow may exist, and while it lives, no other
    // borrow (mutable OR immutable) of the same value may exist.
    {
        let m = &mut s;
        m.push_str(", world");
        println!("mutated inside scope: {m}");
    } // the mutable borrow ends at the closing brace (NLL)

    println!("after the mutable borrow ends, immutable reads are fine again: {s}");

    // --- The rules, in one sentence --------------------------------------------
    // You may have EITHER many immutable borrows OR one mutable borrow,
    // never both at the same time, and a mutable borrow requires `mut`.

    // --- Slices -------------------------------------------------------------------
    // A &str is a slice: pointer + length into contiguous data.
    // Slices work on arrays and Vecs too: &arr[start..end].
    let numbers = [10, 20, 30, 40, 50];
    let middle: &[i32] = &numbers[1..4]; // &[20, 30, 40]
    println!("slice = {middle:?}, first = {}", middle[0]);

    // Slices of String views: the classic "split a sentence" pattern.
    let sentence = String::from("the quick brown fox");
    let first_word = first_word(&sentence);
    println!("first word: '{first_word}'");
    // sentence.push_str("!"); // would be fine now: first_word borrow ended

    // --- Borrowing in structs ------------------------------------------------------------
    // A struct can hold references, but then lifetimes matter (lesson 10).
    // Here we keep it simple: the struct owns, methods borrow.
    let mut deck = Deck {
        cards: vec![1, 2, 3],
    };
    deck.shuffle_in_place();
    println!("deck top after in-place shuffle: {:?}", deck.cards);

    // --- References are Copy-like for shared borrows --------------------------------------
    // &T is Copy itself (a fat pointer is two words), so passing it around
    // by value is free. &mut T is NOT Copy: moving a &mut moves the
    // exclusivity, which is exactly what you want.
    let shared = &s;
    let shared_again = shared; // copies the reference
    println!("shared={shared} shared_again={shared_again}");
}

/// Returns a *view* into the input: the borrow lives as long as `sentence`.
/// This signature (input &str -> output &str) is what lesson 10 annotates
/// with lifetimes.
fn first_word(sentence: &str) -> &str {
    let bytes = sentence.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &sentence[..i];
        }
    }
    sentence
}

struct Deck {
    cards: Vec<i32>,
}

impl Deck {
    /// `&mut self` means: this method requires exclusive access to the
    /// receiver for the duration of the call.
    fn shuffle_in_place(&mut self) {
        self.cards.reverse(); // cheap, in-place: no new allocation
    }

    /// `&self` would be the read-only variant.
    fn len(&self) -> usize {
        self.cards.len()
    }
}
