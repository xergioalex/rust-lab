//! Lightning CSS, the real one, called as a library.
//!
//! The first line of the input says `year` and `small` or `pretty`.

#[cfg(target_arch = "wasm32")]
mod luck;

use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};
use lightningcss::targets::{Browsers, Targets};

/// Versions are kept as major, minor and patch in one number.
const fn version(major: u32) -> Option<u32> {
    Some(major << 16)
}

/// The browsers that were common in a given year.
fn browsers(year: u32) -> Browsers {
    let (chrome, firefox, safari) = match year {
        ..2018 => (49, 45, 9),
        2018..2021 => (69, 62, 12),
        2021..2024 => (90, 88, 14),
        _ => (131, 132, 18),
    };
    Browsers {
        chrome: version(chrome),
        firefox: version(firefox),
        safari: version(safari),
        ..Browsers::default()
    }
}

/// The new style sheet, or the place and the reason of the mistake.
pub fn compile(source: &str, year: u32, small: bool) -> Result<String, String> {
    let targets = Targets::from(browsers(year));
    let explain =
        |line: u32, column: u32, reason: String| format!("{}\t{column}\t{reason}", line + 1);
    let mut sheet = StyleSheet::parse(source, ParserOptions::default()).map_err(|error| {
        let (line, column) = error.loc.as_ref().map_or((0, 1), |at| (at.line, at.column));
        explain(line, column, error.kind.to_string())
    })?;
    sheet
        .minify(MinifyOptions {
            targets,
            ..MinifyOptions::default()
        })
        .map_err(|error| explain(0, 1, error.kind.to_string()))?;
    let printed = sheet.to_css(PrinterOptions {
        minify: small,
        targets,
        ..PrinterOptions::default()
    });
    printed
        .map(|css| css.code)
        .map_err(|error| explain(0, 1, error.kind.to_string()))
}

labkit::text_demo!(|input: &str| {
    let (order, source) = input.split_once('\n').unwrap_or((input, ""));
    let (year, shape) = order.split_once(' ').unwrap_or((order, "pretty"));
    match compile(source, year.parse().unwrap_or(2025), shape == "small") {
        Ok(css) => format!("ok\n{css}"),
        Err(reason) => format!("no\n{reason}"),
    }
});

#[cfg(test)]
mod tests {
    use super::*;

    const NESTED: &str = ".card { color: red; &:hover { color: rgb(0 0 255 / 50%) } }";

    #[test]
    fn an_old_browser_gets_css_that_it_understands() {
        let old = compile(NESTED, 2018, false).unwrap();
        assert!(old.contains(".card:hover {") && !old.contains('&'), "{old}");
        assert!(compile(NESTED, 2025, false).unwrap().contains('&'));
    }

    #[test]
    fn small_is_smaller_and_says_the_same() {
        assert_eq!(
            compile("a { color: #ff0000; margin: 0px 0px }", 2025, true).unwrap(),
            "a{color:red;margin:0}"
        );
    }

    #[test]
    fn a_mistake_has_a_place() {
        let reason = compile("a { color: red }\nb { ", 2025, false);
        assert!(reason.is_ok(), "CSS forgives an open brace at the end");
        let reason = compile("a { color: red }\n} b {}", 2025, false).unwrap_err();
        assert!(reason.starts_with("2\t"), "{reason}");
    }
}
