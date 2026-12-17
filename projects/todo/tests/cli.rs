//! Integration tests: drive the real `todo` binary end to end.
//!
//! Unit tests (in src/) call `run` directly; these spawn the compiled
//! executable exactly as a user would, with `TODO_FILE` pointing at a
//! throwaway file so tests never touch a real `todos.tsv`.

use std::path::PathBuf;
use std::process::{Command, Output};

/// A temp storage file unique to this test process and test name.
/// Dropping it deletes the file, even if the test panics.
struct TempStore(PathBuf);

impl TempStore {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("todo_cli_{}_{}.tsv", std::process::id(), name));
        let _ = std::fs::remove_file(&path);
        TempStore(path)
    }

    fn todo(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_todo"))
            .args(args)
            .env("TODO_FILE", &self.0)
            .output()
            .expect("spawn todo")
    }
}

impl Drop for TempStore {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn add_list_done_remove_flow() {
    let store = TempStore::new("flow");

    assert!(store.todo(&["add", "buy milk"]).status.success());
    assert!(store.todo(&["add", "learn rust"]).status.success());

    let list = stdout(&store.todo(&["list"]));
    assert!(list.contains("buy milk"), "list was: {list}");
    assert!(list.contains("learn rust"), "list was: {list}");

    assert!(store.todo(&["done", "1"]).status.success());
    assert!(store.todo(&["remove", "2"]).status.success());

    let list = stdout(&store.todo(&["list"]));
    assert!(list.contains("buy milk"));
    assert!(!list.contains("learn rust"));
}

#[test]
fn empty_store_lists_placeholder() {
    let store = TempStore::new("empty");
    let out = store.todo(&["list"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("(no tasks)"));
}

#[test]
fn unknown_command_and_bad_id_fail() {
    let store = TempStore::new("errors");
    assert!(!store.todo(&["frobnicate"]).status.success());
    assert!(!store.todo(&["done", "not-a-number"]).status.success());
    assert!(!store.todo(&["done", "42"]).status.success());
}
