//! The same small server as `heartbeat.c`, in Rust: it repeats a word and
//! believes the length that the visitor declares.

/// What lives in memory next to the message. Everything here is invented.
const NEIGHBORS: &str = " user=ana; password=correct-horse-battery; card=0000-0000-0000-0000; ";

/// The straightforward version. A length that lies stops the program.
fn echo(message: &str, declared: usize) -> &str {
    &message[..declared]
}

/// The version that expects lies.
fn careful(message: &str, declared: usize) -> Option<&str> {
    message.get(..declared)
}

// Takes the version, the declared length and the message, with spaces.
labkit::text_demo!(|input: &str| {
    let mut parts = input.splitn(3, ' ');
    let version = parts.next().unwrap_or("");
    let declared = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let message = parts.next().unwrap_or("");
    // The secret is here too, as close as in C. Nobody can reach it by mistake.
    let memory = format!("{message}{NEIGHBORS}");
    let message = &memory[..message.len()];
    match version {
        "careful" => careful(message, declared)
            .unwrap_or("I do not have that many letters.")
            .to_string(),
        _ => echo(message, declared).to_string(),
    }
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_honest_visitor_gets_the_word_back() {
        assert_eq!(echo("hello", 5), "hello");
        assert_eq!(careful("hello", 5), Some("hello"));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn a_lie_stops_the_simple_version() {
        echo("hello", 60);
    }

    #[test]
    fn a_lie_gets_a_polite_no_from_the_careful_one() {
        assert_eq!(careful("hello", 60), None);
        // Half of a letter is not a letter either.
        assert_eq!(careful("ñ", 1), None);
    }
}
