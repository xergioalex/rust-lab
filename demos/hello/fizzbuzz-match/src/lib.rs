//! FizzBuzz, where the compiler checks that no case is missing.

/// The word for one number. All four combinations must be here: remove one
/// and the program does not compile.
pub fn say(n: u32, fizz: u32, buzz: u32) -> String {
    match (n.is_multiple_of(fizz), n.is_multiple_of(buzz)) {
        (true, true) => "FizzBuzz".to_string(),
        (true, false) => "Fizz".to_string(),
        (false, true) => "Buzz".to_string(),
        (false, false) => n.to_string(),
    }
}

/// Takes "fizz buzz last" and answers one word per line.
pub fn play(input: &str) -> String {
    let numbers: Vec<u32> = input.split(' ').flat_map(str::parse).collect();
    let [fizz, buzz, last] = numbers[..] else {
        return "I need three numbers".to_string();
    };
    let words: Vec<String> = (1..=last.min(200)).map(|n| say(n, fizz, buzz)).collect();
    words.join("\n")
}

labkit::text_demo!(play);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_rules() {
        assert_eq!(play("3 5 5"), "1\n2\nFizz\n4\nBuzz");
        assert_eq!(say(15, 3, 5), "FizzBuzz");
    }

    #[test]
    fn zero_divides_nothing_and_crashes_nothing() {
        assert_eq!(play("0 5 5"), "1\n2\n3\n4\nBuzz");
    }
}
