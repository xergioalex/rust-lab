//! Project: minigrep — a tiny grep, zero dependencies.
//!
//! Run me:  cargo run -p minigrep -- the src/
//!          cargo run -p minigrep -- -i -n THE src/main.rs
//!
//! This is the classic "mini grep" from the Rust book, restructured:
//!   matcher — the matching rules (pure functions, fully unit-tested)
//!   main    — argument parsing, file walking, IO (side effects kept thin)

mod matcher;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("minigrep: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Pure-ish entry point: returns the exit code, prints via stdout,
/// errors bubble up as io::Error. Tests drive this function directly.
fn run(args: &[String]) -> io::Result<ExitCode> {
    let (query, files, opts) = matcher::parse_args(args);

    if query.is_empty() {
        eprintln!("usage: minigrep [OPTIONS] <PATTERN> [FILE...]");
        eprintln!("  -i  ignore case");
        eprintln!("  -n  show line numbers");
        eprintln!("with no files, reads standard input");
        return Ok(ExitCode::FAILURE);
    }

    let stdout = io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    let mut matched_any = false;

    if files.is_empty() {
        // Read stdin as one "file" named <stdin>.
        let stdin = io::stdin();
        for (lineno, line) in stdin.lines().enumerate() {
            let line = line?;
            if matcher::line_matches(&line, &query, &opts) {
                matched_any = true;
                matcher::emit(&mut out, "<stdin>", &line, &opts, lineno + 1)?;
            }
        }
    } else {
        // Expand directories into the files they contain (recursively), so
        // `minigrep the src/` works like `grep -r`.
        let mut paths = Vec::new();
        for arg in &files {
            collect_files(Path::new(arg), &mut paths)?;
        }
        for path in &paths {
            let content = match fs::read_to_string(path) {
                Ok(c) => c,
                // A binary (non-UTF-8) file is not an error worth aborting the
                // whole search for: skip it, like grep does, and keep going.
                Err(e) if e.kind() == io::ErrorKind::InvalidData => continue,
                Err(e) => return Err(e),
            };
            let name = path.display().to_string();
            for (lineno, line) in content.lines().enumerate() {
                if matcher::line_matches(line, &query, &opts) {
                    matched_any = true;
                    matcher::emit(&mut out, &name, line, &opts, lineno + 1)?;
                }
            }
        }
    }

    if !matched_any {
        // grep exits non-zero when nothing matched — scripts rely on it.
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}

/// Push `path` onto `out` if it is a file, or every file beneath it if it is
/// a directory. Entries are sorted so the output order is deterministic
/// (`read_dir` makes no ordering promise).
fn collect_files(path: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if path.is_dir() {
        let mut entries = fs::read_dir(path)?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<io::Result<Vec<_>>>()?;
        entries.sort();
        for entry in entries {
            collect_files(&entry, out)?;
        }
    } else {
        out.push(path.to_path_buf());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_is_usage_error() {
        let code = run(&[]).unwrap();
        assert_eq!(code, ExitCode::FAILURE);
    }

    #[test]
    fn missing_file_is_an_error_not_a_panic() {
        // A missing file is a handled error (Err), not a panic.
        let result = run(&["pattern".into(), "does_not_exist_xyz".into()]);
        assert!(result.is_err());
    }

    #[test]
    fn directories_are_searched_recursively() {
        // This crate's own src/ holds main.rs and matcher.rs.
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut paths = Vec::new();
        collect_files(&src, &mut paths).unwrap();
        let names: Vec<_> = paths
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(names, ["main.rs", "matcher.rs"]);
    }
}
