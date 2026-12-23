//! The first program, with a twist: Rust counts letters and bytes apart.

const LONGEST: usize = 40;

/// Greets someone by name.
pub fn greet(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        return "Hello, whoever you are!".to_string();
    }

    let letters = name.chars().count();
    assert!(
        letters <= LONGEST,
        "{letters} letters? I can only greet {LONGEST}"
    );

    let bytes = name.len();
    let noun = if letters == 1 { "letter" } else { "letters" };
    format!("Hello, {name}! You are {letters} {noun} long and weigh {bytes} bytes.")
}

labkit::text_demo!(greet);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(
            greet(" Ana "),
            "Hello, Ana! You are 3 letters long and weigh 3 bytes."
        );
    }

    #[test]
    fn an_accent_weighs_more() {
        assert!(greet("José").contains("4 letters long and weigh 5 bytes"));
    }

    #[test]
    fn silence_is_a_fine_answer() {
        assert_eq!(greet("  "), "Hello, whoever you are!");
    }

    #[test]
    #[should_panic(expected = "41 letters?")]
    fn refuses_a_name_that_never_ends() {
        greet(&"a".repeat(41));
    }
}
