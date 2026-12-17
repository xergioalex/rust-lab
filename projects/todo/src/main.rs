//! Project: todo — a small persistent task manager, zero dependencies.
//!
//! Run me:  cargo run -p todo -- add "buy milk"
//!          cargo run -p todo -- list
//!          cargo run -p todo -- done 1
//!
//! The app is three modules with clear boundaries:
//!   task  — the domain types (Task, Status)
//!   store — persistence (load/save, tab-separated lines)
//!   main  — CLI parsing and output (the only place that prints)

mod store;
mod task;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use task::{Status, Task};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let path = env::var_os("TODO_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new("todos.tsv").to_path_buf());

    match run(&args, &path) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("todo: {e}");
            ExitCode::FAILURE
        }
    }
}

/// All CLI logic lives here so tests can call it without spawning a process.
fn run(args: &[String], path: &Path) -> std::io::Result<ExitCode> {
    let mut tasks = store::load(path)?;

    let command = args.first().map(String::as_str).unwrap_or("help");
    // `done`/`remove` take an id; `add` takes text.
    match command {
        "add" => {
            let text = args.get(1).cloned().unwrap_or_default();
            if text.trim().is_empty() {
                eprintln!("usage: todo add \"<text>\"");
                return Ok(ExitCode::FAILURE);
            }
            let id = next_id(&tasks);
            tasks.push(Task::new(id, text));
            store::save(path, &tasks)?;
            println!("added task {id}");
        }
        "list" | "ls" => {
            if tasks.is_empty() {
                println!("(no tasks)");
            }
            for task in &tasks {
                println!("{task}");
            }
        }
        "done" => {
            let id = parse_id(args.get(1))?;
            match tasks.iter_mut().find(|t| t.id == id) {
                Some(task) => {
                    task.status = Status::Done;
                    store::save(path, &tasks)?;
                    println!("completed task {id}");
                }
                None => {
                    eprintln!("no task with id {id}");
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
        "remove" | "rm" => {
            let id = parse_id(args.get(1))?;
            let before = tasks.len();
            tasks.retain(|t| t.id != id);
            if tasks.len() == before {
                eprintln!("no task with id {id}");
                return Ok(ExitCode::FAILURE);
            }
            store::save(path, &tasks)?;
            println!("removed task {id}");
        }
        "clear" => {
            tasks.clear();
            store::save(path, &tasks)?;
            println!("cleared all tasks");
        }
        "help" | "-h" | "--help" => {
            println!("todo — a tiny task manager");
            println!("usage:");
            println!("  todo add \"<text>\"   add a task");
            println!("  todo list             list tasks");
            println!("  todo done <id>        mark a task done");
            println!("  todo remove <id>      delete a task");
            println!("  todo clear             delete all tasks");
            println!("storage: {}", path.display());
        }
        other => {
            eprintln!("todo: unknown command {other:?}");
            eprintln!("try `todo help`");
            return Ok(ExitCode::FAILURE);
        }
    }

    Ok(ExitCode::SUCCESS)
}

fn next_id(tasks: &[Task]) -> u32 {
    tasks.iter().map(|t| t.id).max().map_or(1, |max| max + 1)
}

fn parse_id(arg: Option<&String>) -> std::io::Result<u32> {
    match arg {
        Some(s) => s.trim().parse::<u32>().map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("bad id {s:?}: {e}"),
            )
        }),
        None => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "missing id",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let mut p = env::temp_dir();
        p.push(format!("todo_test_{}_{}", std::process::id(), name));
        p
    }

    #[test]
    fn add_then_list_round_trip() {
        let path = temp_path("round_trip");
        let _ = std::fs::remove_file(&path);

        let _ = run(&["add".into(), "write rust".into()], &path).unwrap();
        let _ = run(&["add".into(), "read rust".into()], &path).unwrap();

        let tasks = store::load(&path).unwrap();
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0].text, "write rust");
        assert_eq!(tasks[1].id, 2);
        assert_eq!(tasks[0].status, Status::Todo);

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn done_marks_task() {
        let path = temp_path("done");
        let _ = std::fs::remove_file(&path);

        let _ = run(&["add".into(), "task one".into()], &path).unwrap();
        let _ = run(&["done".into(), "1".into()], &path).unwrap();

        let tasks = store::load(&path).unwrap();
        assert_eq!(tasks[0].status, Status::Done);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn done_missing_id_fails() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        let code = run(&["done".into(), "99".into()], &path).unwrap();
        assert_eq!(code, ExitCode::FAILURE);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn clear_empties_store() {
        let path = temp_path("clear");
        let _ = std::fs::remove_file(&path);

        let _ = run(&["add".into(), "x".into()], &path).unwrap();
        let _ = run(&["clear".into()], &path).unwrap();
        assert!(store::load(&path).unwrap().is_empty());
        std::fs::remove_file(&path).ok();
    }
}
