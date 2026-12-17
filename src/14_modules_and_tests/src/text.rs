//! text module: small string utilities with doc-tested examples.

/// Reverses the order of whitespace-separated words.
///
/// # Examples
///
/// ```
/// use modules_and_tests_lib::text::reverse_words;
/// assert_eq!(reverse_words("hello world"), "world hello");
/// ```
///
/// Doc comments with ```rust blocks are compiled and run by
/// `cargo test` — documentation that cannot rot silently.
pub fn reverse_words(input: &str) -> String {
    input.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}
