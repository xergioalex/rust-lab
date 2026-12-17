//! 02_types_and_functions — scalars, compound types, functions, expressions.
//!
//! Run me:  cargo run --bin 02_types_and_functions

fn main() {
    // --- Scalars -------------------------------------------------------
    // i32 vs u32: signed vs unsigned. f64 is the default float.
    // bool is one byte and has exactly two values.
    let signed: i32 = -42;
    let unsigned: u32 = 42;
    let float: f64 = std::f64::consts::PI; // clippy rejects hand-rolled PI approximations
    let truth: bool = signed < 0;

    println!("signed={signed} unsigned={unsigned} float={float} truth={truth}");

    // Integer overflow is a *debug-mode panic* and release-mode wrapping.
    // Rust never gives you silent wrong numbers in debug builds.
    // let overflow: u8 = 255 + 1; // panics in debug: try it once, then comment out
    let wrapped: u8 = 255_u8.wrapping_add(1); // explicit wrapping when you mean it
    println!("255u8.wrapping_add(1) = {wrapped}");

    // Casting is explicit with `as`. It can lose data; the compiler only
    // warns about some casts, so be deliberate.
    let narrowed = signed as u8; // -42 as u8 == 214 (two's complement)
    println!("-42i32 as u8 = {narrowed}");

    // --- Compound types ------------------------------------------------
    // Tuples: fixed length, mixed types. Destructure with let.
    let pair: (i32, bool, f64) = (7, true, 0.5);
    let (count, flag, ratio) = pair;
    println!("tuple destructure: {count} {flag} {ratio}");

    // Arrays: fixed length, same type, stored on the stack.
    let primes = [2, 3, 5, 7, 11];
    println!("primes[2] = {}, len = {}", primes[2], primes.len());

    // Indexing panics on out-of-bounds; `get` returns Option instead.
    println!("primes.get(99) = {:?} (no panic)", primes.get(99));

    // --- Functions ------------------------------------------------------
    // Function signatures are types: parameters and return.
    // The body is an expression; the trailing expression is the return value.
    println!("fizzbuzz(15) = {}", fizzbuzz(15));
    println!("square(9) = {}", square(9));
    println!("describe('rust') = {}", describe(String::from("rust")));

    // Expressions everywhere: `let` bindings take expression values.
    let area = {
        // a block is an expression too; its last line is the block's value
        let w = 4;
        let h = 6;
        w * h
    };
    println!("block-as-expression area = {area}");
}

/// Classic, but written as a single expression with `match`-free logic
/// so lesson 03 can show match properly.
fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => String::from("fizzbuzz"),
        (0, _) => String::from("fizz"),
        (_, 0) => String::from("buzz"),
        _ => n.to_string(),
    }
}

fn square(x: i64) -> i64 {
    x * x // no `return`, no semicolon: the expression *is* the value
}

/// Taking a `String` by value means the caller hands ownership over.
/// We'll see the consequences of that in lesson 04.
fn describe(s: String) -> String {
    format!("you passed: {s} ({} bytes)", s.len())
}
