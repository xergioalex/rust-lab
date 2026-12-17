//! 08_collections — Vec, String, HashMap, iterators.
//!
//! Run me:  cargo run --bin 08_collections

use std::collections::HashMap;

fn main() {
    // --- Vec: growable array -------------------------------------------------
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.extend([3, 4, 5]); // iterator into vec
    println!("v = {v:?}, len={} cap~{}", v.len(), v.capacity());

    // Indexing panics on out of bounds; prefer iterators or .first().
    let first = v.first(); // Option<&i32>
    println!("get(0) = {first:?}, last = {:?}", v.last());

    // Iterating by reference avoids moving; by value consumes.
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("doubled = {doubled:?}");

    // --- String: growable UTF-8 buffer -----------------------------------------
    let mut s = String::from("hello");
    s.push_str(", ");
    s.push('w');
    s.push_str("orld");
    println!("{s} ({} bytes, {} chars)", s.len(), s.chars().count());

    // Chars vs bytes: UTF-8 means len() != count() for non-ASCII.
    let emoji = "héllo🦀";
    println!(
        "{emoji}: {} bytes vs {} chars",
        emoji.len(),
        emoji.chars().count()
    );

    // --- HashMap ------------------------------------------------------------------
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("ada"), 10);
    scores.insert(String::from("grace"), 8);
    scores.entry(String::from("ada")).or_insert(0); // no-op if present
    *scores.entry(String::from("linus")).or_insert(0) += 1;

    // get returns Option<&V>; entry avoids double lookup on insert.
    for (name, score) in &scores {
        println!("score: {name} = {score}");
    }

    // --- Iterator adaptors: the real language of Rust data wrangling ------------------
    let words = ["apple", "banana", "cherry", "avocado"];
    let result: Vec<String> = words
        .iter()
        .filter(|w| w.starts_with('a'))
        .map(|w| w.to_uppercase())
        .collect();
    println!("a-words upper: {result:?}");

    // fold: reduce to a single value.
    let product: i32 = (1..=5).product(); // std has ready-made adapters
    println!("product 1..=5 = {product}");

    // zip, enumerate, skip/take, chain.
    let a = [1, 2, 3];
    let b = [10, 20, 30];
    let zipped: Vec<_> = a.iter().zip(b.iter()).map(|(x, y)| x + y).collect();
    println!("zipped sums: {zipped:?}");
    for (i, word) in words.iter().enumerate().take(2) {
        println!("word[{i}] = {word}");
    }

    // --- Deque and BTreeMap: when order matters ----------------------------------------
    use std::collections::{BTreeMap, VecDeque};
    let mut q = VecDeque::new();
    q.push_back(1);
    q.push_front(0);
    println!("deque: {q:?}");

    let mut bt: BTreeMap<i32, &str> = BTreeMap::new();
    bt.insert(3, "three");
    bt.insert(1, "one");
    bt.insert(2, "two");
    // BTreeMap keeps keys sorted: iteration is ordered.
    println!("btree sorted: {bt:?}");
}
