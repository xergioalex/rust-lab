//! Compares two texts line by line, and marks the words that changed.

use serde::Serialize;
use similar::{Algorithm, ChangeTag, TextDiff};

/// Separates the two texts. It cannot be typed by accident.
const BORDER: char = '\u{1e}';

#[derive(Serialize)]
struct Line {
    sign: char,
    /// Each part says if it is the changed one.
    parts: Vec<(bool, String)>,
}

#[derive(Serialize)]
struct Report {
    similarity: f32,
    lines: Vec<Line>,
    patch: String,
}

pub fn compare(input: &str) -> String {
    let (before, after) = input.split_once(BORDER).unwrap_or((input, ""));
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Myers)
        .newline_terminated(true)
        .diff_lines(before, after);

    // The usual version stops after a while, and for that it needs a clock.
    // This one never asks for the time, so it also works in WebAssembly.
    let lines = diff
        .ops()
        .iter()
        .flat_map(|op| diff.iter_inline_changes_deadline(op, None))
        .map(|change| Line {
            sign: match change.tag() {
                ChangeTag::Delete => '-',
                ChangeTag::Insert => '+',
                ChangeTag::Equal => ' ',
            },
            parts: change
                .iter_strings_lossy()
                .map(|(changed, text)| (changed, text.trim_end_matches('\n').to_string()))
                .collect(),
        })
        .collect();
    let report = Report {
        similarity: diff.ratio(),
        lines,
        patch: diff.unified_diff().header("before", "after").to_string(),
    };
    serde_json::to_string(&report).expect("a report is always valid JSON")
}

labkit::text_demo!(compare);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_only_the_word_that_changed() {
        let answer = compare("the cat sleeps\n\u{1e}the dog sleeps\n");
        assert!(answer.contains(r#"[true,"cat"]"#) && answer.contains(r#"[true,"dog"]"#));
    }

    #[test]
    fn equal_texts_have_an_empty_patch() {
        assert!(compare("a\n\u{1e}a\n").ends_with(r#""patch":""}"#));
    }
}
