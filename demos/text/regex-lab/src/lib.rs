//! Finds a pattern in a text and cuts the text in pieces that can be painted.

use regex::RegexBuilder;
use serde::Serialize;

#[derive(Serialize)]
struct Piece<'t> {
    text: &'t str,
    /// The number of the match, or nothing for the text between matches.
    #[serde(skip_serializing_if = "Option::is_none")]
    found: Option<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    groups: Vec<(String, &'t str)>,
}

/// The first line is the pattern, and the rest is the text.
pub fn search(input: &str) -> String {
    let (pattern, text) = input.split_once('\n').unwrap_or((input, ""));
    // A visitor writes the pattern, so its compiled form has a limit too.
    let regex = match RegexBuilder::new(pattern)
        .size_limit(1 << 20)
        .multi_line(true)
        .build()
    {
        Ok(regex) => regex,
        Err(error) => return format!("error {error}"),
    };
    let names: Vec<_> = regex.capture_names().collect();
    let mut pieces = Vec::new();
    let mut end = 0;
    for (number, found) in regex.captures_iter(text).enumerate().take(2000) {
        let whole = found.get_match();
        if whole.start() > end {
            pieces.push(Piece {
                text: &text[end..whole.start()],
                found: None,
                groups: vec![],
            });
        }
        let groups = (1..found.len())
            .filter_map(|i| {
                let name = names[i].map_or(i.to_string(), str::to_string);
                Some((name, found.get(i)?.as_str()))
            })
            .collect();
        pieces.push(Piece {
            text: whole.as_str(),
            found: Some(number + 1),
            groups,
        });
        end = whole.end();
    }
    if end < text.len() {
        pieces.push(Piece {
            text: &text[end..],
            found: None,
            groups: vec![],
        });
    }
    serde_json::to_string(&pieces).expect("pieces are always valid JSON")
}

labkit::text_demo!(search);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_keep_their_names() {
        let answer = search("(?<year>\\d{4})-(\\d\\d)\nborn 2015-05");
        assert!(answer.contains(r#"[["year","2015"],["2","05"]]"#));
    }

    #[test]
    fn the_pattern_that_hangs_others_is_harmless() {
        let text = format!("{}!", "a".repeat(100_000));
        assert!(!search(&format!("^(a+)+$\n{text}")).contains("found"));
    }

    #[test]
    fn a_pattern_that_grows_too_much_is_refused() {
        assert!(search("((a{1000}){1000}){1000}\n").starts_with("error"));
    }

    #[test]
    fn looking_back_is_not_supported() {
        assert!(search("(a)\\1\naa").contains("backreferences are not supported"));
    }
}
