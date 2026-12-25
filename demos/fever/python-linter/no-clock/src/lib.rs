//! A clock that never moves, with the shape of `web-time`.

pub use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant;

impl Instant {
    pub fn now() -> Self {
        Instant
    }

    pub fn elapsed(&self) -> Duration {
        Duration::ZERO
    }

    pub fn duration_since(&self, _: Instant) -> Duration {
        Duration::ZERO
    }
}
