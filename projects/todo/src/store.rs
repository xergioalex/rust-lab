//! Persistence for the todo app: one task per line, tab-separated.
//!
//! Format: `<id>\t<status>\t<text>` with `\t` and `\n` escaped in text.
//! No JSON crate needed — the format is trivial and human-editable.

use std::fs;
use std::io;
use std::path::Path;

use crate::task::{Status, Task};

/// Load all tasks. A missing file means "no tasks yet", not an error.
pub fn load(path: &Path) -> io::Result<Vec<Task>> {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };

    let mut tasks = Vec::new();
    for (lineno, line) in content.lines().enumerate() {
        match parse_line(line) {
            Some(task) => tasks.push(task),
            None => eprintln!("todo: skipping malformed line {}: {line:?}", lineno + 1),
        }
    }
    Ok(tasks)
}

/// Save all tasks atomically enough for a lab: write, then the OS flushes.
pub fn save(path: &Path, tasks: &[Task]) -> io::Result<()> {
    let mut content = String::new();
    for task in tasks {
        content.push_str(&serialize_line(task));
        content.push('\n');
    }
    fs::write(path, content)
}

fn serialize_line(task: &Task) -> String {
    format!(
        "{}\t{}\t{}",
        task.id,
        task.status.as_str(),
        escape(&task.text)
    )
}

fn parse_line(line: &str) -> Option<Task> {
    let mut parts = line.splitn(3, '\t');
    let id: u32 = parts.next()?.parse().ok()?;
    let status = Status::parse(parts.next()?)?;
    let text = unescape(parts.next()?);
    Some(Task { id, text, status })
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_fields() {
        let tasks = vec![
            Task::new(1, "simple".into()),
            Task::new(2, "has\ttab".into()),
            Task::new(3, "back\\slash".into()),
        ];
        let lines: Vec<String> = tasks.iter().map(serialize_line).collect();
        assert_eq!(lines.len(), 3);

        let parsed: Vec<Task> = lines.iter().filter_map(|l| parse_line(l)).collect();
        assert_eq!(parsed, tasks);
    }

    #[test]
    fn escape_unescape_is_involutive() {
        for s in ["", "plain", "a\tb", "a\nb", "a\\b", "mixed \t\n\\ end"] {
            assert_eq!(unescape(&escape(s)), s);
        }
    }

    #[test]
    fn malformed_lines_are_skipped_not_fatal() {
        assert!(parse_line("not-a-task").is_none());
        assert!(parse_line("1\tunknown\ttext").is_none());
        assert!(parse_line("7\ttodo\tok").is_some());
    }
}
