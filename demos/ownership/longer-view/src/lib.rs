//! Returns a view of the longer text, without copying a single letter.

/// `'a` says: what I return points into `left` or into `right`, so keep both
/// alive while you use it.
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if right.chars().count() > left.chars().count() {
        right
    } else {
        left
    }
}

/// Takes two lines. Answers where the winner starts inside the input and how
/// many bytes it has: proof that it is the same memory.
pub fn locate(input: &str) -> String {
    let (left, right) = input.split_once('\n').unwrap_or((input, ""));
    let winner = longer(left, right);
    let start = winner.as_ptr() as usize - input.as_ptr() as usize;
    format!("{start} {}", winner.len())
}

labkit::text_demo!(locate);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_into_the_input() {
        assert_eq!(locate("sun\nmoon"), "4 4");
        assert_eq!(locate("planet\nmoon"), "0 6");
    }

    #[test]
    fn a_tie_goes_to_the_left_and_letters_count_not_bytes() {
        assert_eq!(longer("ñññ", "abc"), "ñññ");
        assert_eq!(longer("ñññ", "abcd"), "abcd");
    }
}
