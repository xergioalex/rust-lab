//! The same text seen three ways: bytes, characters and what a person sees.

use unicode_segmentation::UnicodeSegmentation;

/// One line per visible symbol: the symbol, then each of its characters as
/// "code point:bytes".
pub fn explore(text: &str) -> String {
    let symbols: Vec<String> = text
        .graphemes(true)
        .map(|symbol| {
            let chars: Vec<String> = symbol
                .chars()
                .map(|c| {
                    let mut buffer = [0; 4];
                    let bytes = c.encode_utf8(&mut buffer).bytes();
                    let hex: Vec<String> = bytes.map(|b| format!("{b:02x}")).collect();
                    format!("U+{:04X}:{}", c as u32, hex.join("-"))
                })
                .collect();
            format!("{}\t{}", symbol.escape_debug(), chars.join(" "))
        })
        .collect();
    symbols.join("\n")
}

labkit::text_demo!(explore);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_letter_can_be_two_bytes() {
        assert_eq!(explore("ñ"), "ñ\tU+00F1:c3-b1");
    }

    #[test]
    fn a_family_is_one_symbol_made_of_five_characters() {
        let family = explore("👨‍👩‍👧");
        assert_eq!(family.lines().count(), 1);
        assert_eq!(family.matches("U+").count(), 5);
    }
}
