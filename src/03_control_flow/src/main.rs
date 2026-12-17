//! 03_control_flow — if/else, loop/while/for, match, if let, patterns.
//!
//! Run me:  cargo run --bin 03_control_flow

#![allow(dead_code)]
fn main() {
    // --- if / else as expressions ----------------------------------------
    // `if` in Rust is an expression: branches must agree on a type, and
    // the whole thing can be bound to a `let`.
    let n = 7;
    let label = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {label}");

    // --- loop: the infinite loop that returns a value -----------------------
    // `loop { ... }` evaluates to the value of a `break <expr>`.
    let mut countdown = 5;
    let shouted = loop {
        if countdown == 0 {
            break "liftoff"; // break carries a value out of the loop
        }
        countdown -= 1;
    };
    println!("countdown ended with: {shouted}");

    // --- while / for ----------------------------------------------------
    // `for x in collection` is the idiomatic iteration; no manual index.
    let words = ["alpha", "beta", "gamma"];
    for (i, word) in words.iter().enumerate() {
        println!("  {i}: {word}");
    }

    // Ranges are iterators too: inclusive..exclusive, and ..= for inclusive.
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    println!("sum 1..=10 = {sum}");

    // `while` exists but Rust prefers `for` + iterators for collections.
    let mut fuel = 3;
    while fuel > 0 {
        println!("fuel left: {fuel}");
        fuel -= 1;
    }

    // --- match: exhaustive pattern matching --------------------------------
    // match must cover every case; the compiler checks exhaustiveness.
    let code = 404;
    let message = match code {
        200 => "OK",
        301 | 302 => "redirect", // or-patterns
        404 => "not found",
        500..=599 => "server error", // range pattern
        _ => "something else",       // catch-all
    };
    println!("status {code} -> {message}");

    // Patterns can bind values: `Enum::Variant(x)` pulls the payload out.
    enum Shape {
        Circle(f64),
        Rect(f64, f64),
    }
    let s = Shape::Rect(3.0, 4.0);
    let area = match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect(w, h) => w * h,
    };
    println!("area = {area}");

    // --- if let: match for one pattern ------------------------------------
    // Useful when you only care about one variant and want to ignore the rest.
    let maybe: Option<i32> = Some(10);
    if let Some(v) = maybe {
        println!("unwrapped via if let: {v}");
    }

    // --- bindings and guards ------------------------------------------------
    let pair = (2, 3);
    match pair {
        (a, b) if a == b => println!("equal"),
        (0, _) => println!("first is zero"),
        (a, b) => println!("a={a} b={b}, not equal"),
    }
}
