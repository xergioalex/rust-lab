//! Integration test: drive the real binary end to end.
//!
//! CARGO_BIN_EXE_minigrep is set by cargo to the built binary's path,
//! so this exercises the same executable a user would run.

use std::io::Write;
use std::process::{Command, Stdio};

fn minigrep() -> Command {
    Command::new(env!("CARGO_BIN_EXE_minigrep"))
}

fn search(args: &[&str], input: &str) -> (String, i32) {
    // Empty-string args mean "stdin mode": drop them before spawning.
    let real_args: Vec<&str> = args.iter().copied().filter(|a| !a.is_empty()).collect();
    let mut child = minigrep()
        .args(real_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn minigrep");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write stdin");

    let out = child.wait_with_output().expect("wait");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn finds_matching_lines_from_stdin() {
    // Empty second arg means "no files": minigrep reads stdin.
    let (stdout, code) = search(
        &["rust", ""],
        "one rust line\ntwo other line\nthree rust too\n",
    );
    assert_eq!(code, 0);
    assert_eq!(stdout, "one rust line\nthree rust too\n");
}

#[test]
fn ignore_case_flag_works() {
    let (stdout, code) = search(&["-i", "RUST", ""], "Hello Rust\nhello world\n");
    assert_eq!(code, 0);
    assert_eq!(stdout, "Hello Rust\n");
}

#[test]
fn line_numbers_flag_works() {
    let (stdout, _) = search(&["-n", "line", ""], "first line\nsecond\n");
    assert_eq!(stdout, "<stdin>:1:first line\n");
}

#[test]
fn no_match_exits_failure() {
    let (_, code) = search(&["zzz", ""], "nothing here\n");
    assert_eq!(code, 1);
}
