//! 01_hello_basics — printing, variables, shadowing, formatting.
//!
//! Run me:  cargo run --bin 01_hello_basics   (or `make run MODULE=01_hello_basics`)

fn main() {
    // `println!` is a macro, not a function. It writes to stdout with a
    // trailing newline and checks the format string at compile time.
    println!("Hello, world!");

    // Variables are immutable by default. This is the single biggest
    // difference from most languages you may have used: changing a value
    // is the exception, not the rule.
    let language = "Rust";
    // println!("the language is {language}"); // uncomment if you dare
    let _unused = language;

    // `mut` opts a binding into mutation. Mutation is explicit and local.
    let mut counter = 0;
    counter += 1;
    counter -= 0; // no-op on purpose: the type system allows it, so do it
    println!("counter after += and -=: {counter}");

    // Shadowing creates a *new* binding with the same name. Unlike `mut`,
    // shadowing can change the type of the value entirely.
    let hours = 90;
    let hours = hours % 24; // shadowed: still an integer, different meaning
    println!("90 mod 24 = {hours}");

    let _shadowed_to_float = 3.0_f64; // pretend we converted; shadowing allows it

    // Formatting: `{}` uses Display, `{:?}` uses Debug. Debug requires
    // types to implement the `Debug` trait; most std types do.
    let name = "Ada";
    let year = 1843_u32;
    println!("{name} published her famous notes in {year:?} (Debug of u32 == Display here)");

    // Positional and named arguments, plus width/precision specifiers.
    let subject = "computers";
    let object = "biology";
    println!("{0} love {1}", subject, object);
    println!("{:>8.2}", 25.467_f64); // right-aligned in width 8, two decimals

    // Constants: must have an explicit type, can't be shadowed, live forever.
    const SECONDS_PER_DAY: u64 = 86_400;
    println!("seconds per day: {SECONDS_PER_DAY}");

    // The value of the last expression in a function is its return value.
    // `main` returns `()`, the unit type — think "void, but a real value".
    let unit: () = say_nothing();
    println!("main returned the unit value: {unit:?}");
}

/// A function with no parameters and no return value.
/// In Rust the "nothing" type is written `()` and called *unit*.
fn say_nothing() {}
