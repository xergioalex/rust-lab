//! 04_ownership — move semantics, Copy vs Clone, String vs &str.
//!
//! Run me:  cargo run --bin 04_ownership
//!
//! Ownership is THE idea of Rust. Everything here is enforced by the
//! compiler; there is no runtime cost and no garbage collector.

fn main() {
    // --- Move semantics ---------------------------------------------------
    // A `String` owns a heap buffer. Assigning it to another variable
    // *moves* ownership: the old binding is invalidated.
    let s1 = String::from("hello");
    let s2 = s1; // move: s1 is now invalid
                 // println!("{s1}"); // compile error: value borrowed after move
    println!("s2 owns the buffer: {s2}");

    // Functions take ownership by value unless told otherwise.
    take_ownership(String::from("transient"));
    // give_ownership_back proves the value can travel and return.
    let recovered = give_ownership_back(String::from("home"));
    println!("recovered: {recovered}");

    // --- Copy types ------------------------------------------------------------
    // Types that are trivially copyable (integers, bools, chars, floats,
    // tuples/channels/arrays of Copy types) implement `Copy`: assignment
    // copies instead of moving, and the original stays valid.
    let x = 5;
    let y = x; // copy, not move
    println!("x still valid after y = x: x={x} y={y}");

    // String is NOT Copy: it manages heap memory, so it moves.
    // let bad = String::from("no"); let also_bad = bad; // would move
    // --- Clone --------------------------------------------------------------------
    // When you *want* a deep copy of a non-Copy type, say so explicitly
    // with `.clone()`. The cost is visible at the call site.
    let original = String::from("original");
    let copied = original.clone();
    println!("original={original} copied={copied} (explicit deep copy)");

    // --- Vec is the same story ------------------------------------------------------
    let v1 = vec![1, 2, 3];
    let v2 = v1; // move
                 // println!("{v1:?}"); // error: v1 moved into v2
    println!("v2 = {v2:?}");

    // --- &str vs String ----------------------------------------------------------------
    // `&str` is a *view* (pointer + length) into some string data; it does
    // not own anything. Function parameters that only read should take &str.
    let owned = String::from("borrowed view");
    print_view(&owned); // &String coerces to &str (deref coercion)
    print_view("string literals are &'static str"); // literals live forever

    // --- Slices of Copy types are Copy too ---------------------------------------------------
    // (Not shown: slices themselves are fat pointers, not Copy. See 05.)

    // The rule of thumb:
    //   1. Each value has one owner.
    //   2. Only one owner at a time, unless you borrow (lesson 05).
    //   3. When the owner goes out of scope, the value is dropped.
    println!("ownership rules applied without a single gc pause.");
}

/// Takes a String *by value*: the caller's value is moved in and dropped
/// at the end of this function. This is "pass by move".
fn take_ownership(s: String) {
    println!("take_ownership consumed: {s}");
} // s dropped here; the caller cannot use it anymore

/// Returns ownership to the caller. Moving out of a function is as
/// cheap as moving in: just pointer copies, no allocation.
fn give_ownership_back(s: String) -> String {
    s
}

/// Takes a &str *view*: no ownership changes hands, the caller keeps
/// its String. This is the signature most read-only functions want.
fn print_view(view: &str) {
    println!("view: {view} ({}) bytes", view.len());
}
