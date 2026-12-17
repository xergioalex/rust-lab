//! Matching rules for minigrep: pure functions, no IO.
//!
//! Keeping matching separate from file walking means the interesting
//! logic is trivially testable, and swapping in a regex later would
//! touch only this file.

use std::io::{self, Write};

/// Parsed command-line options + the query.
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub ignore_case: bool,
    pub line_numbers: bool,
}

/// Split argv into (query, files, options). The first non-flag argument
/// is the query; everything after it is a file to search.
pub fn parse_args(args: &[String]) -> (String, Vec<String>, Options) {
    let mut opts = Options::default();
    let mut query = String::new();
    let mut files = Vec::new();
    let mut seen_query = false;

    for arg in args {
        if !seen_query {
            match arg.as_str() {
                "-i" => opts.ignore_case = true,
                "-n" => opts.line_numbers = true,
                "-in" | "-ni" => {
                    opts.ignore_case = true;
                    opts.line_numbers = true;
                }
                other if other.starts_with('-') && other.len() > 1 => {
                    eprintln!("minigrep: unknown flag {other}");
                }
                _ => {
                    query = arg.clone();
                    seen_query = true;
                }
            }
        } else {
            files.push(arg.clone());
        }
    }

    (query, files, opts)
}

/// Does this line contain the query (under the given options)?
pub fn line_matches(line: &str, query: &str, opts: &Options) -> bool {
    if opts.ignore_case {
        line.to_lowercase().contains(&query.to_lowercase())
    } else {
        line.contains(query)
    }
}

/// Print one matching line in grep style:
/// `[file:lineno:]content`
pub fn emit<W: Write>(
    out: &mut W,
    file: &str,
    line: &str,
    opts: &Options,
    lineno: usize,
) -> io::Result<()> {
    if opts.line_numbers {
        writeln!(out, "{file}:{lineno}:{line}")
    } else {
        writeln!(out, "{line}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(case: bool, numbers: bool) -> Options {
        Options {
            ignore_case: case,
            line_numbers: numbers,
        }
    }

    #[test]
    fn case_sensitive_by_default() {
        assert!(line_matches("Hello Rust", "Hello", &opts(false, false)));
        assert!(!line_matches("Hello Rust", "hello", &opts(false, false)));
    }

    #[test]
    fn ignore_case_folds_both_sides() {
        assert!(line_matches("Hello Rust", "HELLO", &opts(true, false)));
        assert!(line_matches("HELLO rust", "hello", &opts(true, false)));
    }

    #[test]
    fn parse_args_extracts_flags_and_files() {
        let args: Vec<String> = ["-i", "-n", "pattern", "a.txt", "b.txt"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let (query, files, o) = parse_args(&args);
        assert_eq!(query, "pattern");
        assert_eq!(files, vec!["a.txt".to_string(), "b.txt".to_string()]);
        assert!(o.ignore_case && o.line_numbers);
    }

    #[test]
    fn parse_args_treats_everything_after_query_as_files() {
        let args: Vec<String> = ["-i", "the", "-not-a-flag"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let (query, files, o) = parse_args(&args);
        assert_eq!(query, "the");
        assert!(o.ignore_case);
        assert_eq!(files, vec!["-not-a-flag".to_string()]);
    }
}
