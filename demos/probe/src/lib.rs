//! Not a demo: the module the tests use to try the bridge.

/// Repeats the text, or fails in the way it is asked to.
pub fn answer(input: &str) -> String {
    match input {
        "panic" => panic!("asked to panic, with ñ and 🦀"),
        "index" => {
            let empty: [u8; 0] = [];
            format!("{}", empty[input.len()])
        }
        "grow" => "g".repeat(3_000_000),
        "memory" => {
            let huge: Vec<u8> = Vec::with_capacity(4_000_000_000);
            format!("{}", huge.capacity())
        }
        "exhaust" => {
            let mut kept: Vec<Vec<u8>> = Vec::new();
            loop {
                kept.push(std::hint::black_box(Vec::with_capacity(1 << 30)));
            }
        }
        "forever" => loop {
            std::hint::spin_loop();
        },
        _ => format!("echo: {input}"),
    }
}

labkit::text_demo!(answer);

#[cfg(test)]
mod tests {
    use super::answer;

    #[test]
    fn echoes() {
        assert_eq!(answer("ñ"), "echo: ñ");
        assert_eq!(answer(""), "echo: ");
    }
}
