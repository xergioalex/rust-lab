//! 11_error_handling — Result, ?, custom errors, panic vs Result.
//!
//! Run me:  cargo run --bin 11_error_handling

#![allow(dead_code)]
use std::fmt;
use std::num::ParseIntError;

/// A custom error type: the "newtype enum" pattern. Real projects grow
/// this into `thiserror`-style enums with one variant per failure mode.
#[derive(Debug)]
enum AppError {
    NotANumber(String),
    Empty,
    Io(std::io::Error),
}

// Display: the human-readable message. (std::error::Error requires it.)
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotANumber(s) => write!(f, "not a number: {s:?}"),
            AppError::Empty => write!(f, "input was empty"),
            AppError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

// std::error::Error: makes AppError interoperate with Box<dyn Error>,
// `?` conversions, and error reporting ecosystems.
impl std::error::Error for AppError {}

// From<ParseIntError> lets `?` convert a ParseIntError into AppError
// automatically. This is the glue that makes ? polymorphic.
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::NotANumber(e.to_string())
    }
}

/// Returns Result<T, E>: the caller decides how to handle failure.
/// `?` on a Result: Ok unwraps, Err converts (via From) and returns early.
fn parse_positive(input: &str) -> Result<u32, AppError> {
    if input.is_empty() {
        return Err(AppError::Empty);
    }
    let n: u32 = input
        .parse()
        .map_err(|_| AppError::NotANumber(input.to_string()))?;
    if n == 0 {
        return Err(AppError::Empty);
    }
    Ok(n)
}

/// The ? operator composed across two error types: parse uses From to
/// become AppError, and the function signature declares the final type.
fn parse_then_double(input: &str) -> Result<u32, AppError> {
    let n = parse_positive(input)?; // Err -> early return, converted
    Ok(n * 2)
}

/// main can return Result: the runtime prints the Debug of the error and
/// exits with a non-zero code. This is the "let it crash" entry point.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // --- Result combinators --------------------------------------------------
    let good = parse_positive("42");
    println!("parse 42: {good:?}");

    // unwrap_or_else / ok_or / map / and_then: functional error handling.
    let via_combinators: Result<u32, AppError> = parse_positive("7").map(|n| n + 1);
    println!("7 + 1 = {via_combinators:?}");

    // --- ? in main --------------------------------------------------------------
    // If parse_then_double fails, main returns Err and the process exits
    // with an error message — no manual unwrap needed.
    let doubled = parse_then_double("21")?;
    println!("21 doubled via ?: {doubled}");

    // --- Collecting Results: filter_map and collect::<Result<Vec, E>> ----------------
    let inputs = ["1", "two", "3", "", "5"];
    let parsed: Result<Vec<u32>, AppError> = inputs.iter().map(|s| parse_positive(s)).collect(); // collect over an iterator of Results short-circuits on first Err
    println!("collect first: {parsed:?}"); // Err(NotANumber("two"))

    // filter_map: skip failures, keep successes.
    let oks: Vec<u32> = inputs.iter().filter_map(|s| s.parse().ok()).collect();
    println!("filter_map oks: {oks:?}"); // [1, 3, 5]

    // --- panic! vs Result ------------------------------------------------------------
    // panic! is for bugs that make continuation meaningless (invariant
    // violations). Result is for expected failures (bad input, missing
    // file, network). Reach for panic only in truly exceptional cases.
    // panic!("this would abort");

    // --- unwrap etiquette ----------------------------------------------------------------
    // In examples/tests, unwrap/expect are fine. In libraries, return Result.
    // expect() adds context to the panic message:
    let always_ok = parse_positive("9").expect("9 should parse");
    println!("expect unwrapped: {always_ok}");

    Ok(())
}
