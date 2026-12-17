//! 07_enums_and_options — enum, Option, pattern matching, unwrap etiquette.
//!
//! Run me:  cargo run --bin 07_enums_and_options

#![allow(dead_code)]
/// An enum whose variants carry data. This is algebraic data types:
/// the product of choices. `Message::Text(String)` is a String *or*
/// nothing else — the type system forces you to handle every variant.
#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 }, // struct-like variant
    Write(String),
    ChangeColor(u8, u8, u8),
}

/// Option<T> is Rust's "maybe": Some(value) or None. There is no null.
/// Every use of a Some must account for the None case, or the compiler
/// complains when you unwrap unsafely... actually the compiler does NOT
/// check unwrap; it checks *matches*. That is the point.
fn find_user(names: &[&str], wanted: &str) -> Option<usize> {
    for (i, name) in names.iter().enumerate() {
        if *name == wanted {
            return Some(i);
        }
    }
    None
}

fn process(msg: Message) {
    // Matching an enum forces exhaustiveness: add a variant and every
    // match on it fails to compile until updated.
    match msg {
        Message::Quit => println!("quit: nothing to do"),
        Message::Move { x, y } => println!("move to ({x}, {y})"),
        Message::Write(text) => println!("write: {text}"),
        Message::ChangeColor(r, g, b) => println!("color: #{r:02x}{g:02x}{b:02x}"),
    }
}

fn main() {
    // --- Option in action --------------------------------------------------
    let names = ["ada", "grace", "linus"];
    let hit = find_user(&names, "grace");
    let miss = find_user(&names, "someone");

    println!("find grace: {hit:?}");
    println!("find someone: {miss:?}");

    // Unwrap or die: only in examples/tests/prototypes.
    // println!("{}", hit.unwrap());

    // match: the honest way.
    match hit {
        Some(i) => println!("grace is user #{i}"),
        None => println!("grace not found (unreachable here, but the compiler checks)"),
    }

    // `unwrap_or` / `unwrap_or_else` / `unwrap_or_default`: provide a fallback.
    let idx = miss.unwrap_or(usize::MAX);
    println!("miss fallback index: {idx}");

    // `?` operator: return early on None/Err. Works in functions returning
    // Option or Result (and compatible types). Lesson 11 goes deep on Result.
    println!("first name via ?: {:?}", first_upper(&names));

    // --- if let / while let / matches! macro ----------------------------------
    if let Some(i) = hit {
        println!("if let says grace is #{i}");
    }
    let mut iter = names.iter();
    #[allow(clippy::while_let_on_iterator)] // while-let over Option is the teaching point
    while let Some(name) = iter.next() {
        print!("{name} ");
    }
    println!();

    // `matches!` is a one-pattern match as a bool expression.
    let ok = matches!(hit, Some(0..=2));
    println!("hit is Some(0..=2): {ok}");

    // --- Custom enums as state machines ---------------------------------------
    // The same pattern powers real parsers and state machines.
    let mut state = State::Idle;
    state = state.tick();
    state = state.tick();
    state = state.tick();
    println!("state after 3 ticks: {state:?}");
}

#[derive(Debug, PartialEq)]
enum State {
    Idle,
    Running,
    Done,
}

impl State {
    fn tick(self) -> Self {
        match self {
            State::Idle => State::Running,
            State::Running => State::Done,
            State::Done => State::Done, // absorbing state
        }
    }
}

/// Returns the first name uppercased, or None if the slice is empty.
/// Uses `?` on an Option: if `names.first()` is None, the function
/// returns None immediately.
fn first_upper(names: &[&str]) -> Option<String> {
    let first = names.first()?; // ? on Option: early return None
    Some(first.to_uppercase())
}
