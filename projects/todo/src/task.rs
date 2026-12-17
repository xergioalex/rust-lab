//! Domain types for the todo app: Task and its Status.

use std::fmt;

/// Lifecycle of a task. Keep the domain small and explicit: a task is
/// either open or done, nothing in between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Todo,
    Done,
}

impl Status {
    /// Stable on-disk spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Done => "done",
        }
    }

    /// Parse the on-disk spelling back into a Status.
    pub fn parse(s: &str) -> Option<Status> {
        match s {
            "todo" => Some(Status::Todo),
            "done" => Some(Status::Done),
            _ => None,
        }
    }
}

/// A single task. `id` is assigned by the store, never by the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub text: String,
    pub status: Status,
}

impl Task {
    pub fn new(id: u32, text: String) -> Self {
        Task {
            id,
            text: text.trim().to_string(),
            status: Status::Todo,
        }
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = match self.status {
            Status::Todo => " ",
            Status::Done => "x",
        };
        write!(f, "[{:>3}] [{}] {}", self.id, mark, self.text)
    }
}
