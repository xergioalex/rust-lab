//! A model of an elevator. The checker visits every situation it can reach and
//! looks for one where it moves with the door open.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

const FLOORS: u8 = 4;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Elevator {
    floor: u8,
    door_open: bool,
    moving: bool,
    /// One bit for each floor with its button pressed.
    calls: u8,
}

impl fmt::Display for Elevator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let door = if self.door_open { "open" } else { "closed" };
        let motor = if self.moving { "moving" } else { "still" };
        write!(f, "{} {door} {motor} {}", self.floor, self.calls)
    }
}

/// The two checks that a tired programmer could forget.
#[derive(Clone, Copy)]
pub struct Checks {
    closed_before_moving: bool,
    stopped_before_opening: bool,
}

impl Elevator {
    /// Everything that could happen next. The world decides which one does.
    fn next(self, checks: Checks) -> Vec<(String, Elevator)> {
        let mut options = Vec::new();
        for floor in 0..FLOORS {
            if self.calls & (1 << floor) == 0 {
                let pressed = Elevator {
                    calls: self.calls | 1 << floor,
                    ..self
                };
                options.push((format!("Someone calls floor {floor}"), pressed));
            }
        }
        let called_here = self.calls & (1 << self.floor) != 0;
        if !self.moving
            && self.calls != 0
            && !called_here
            && (!self.door_open || !checks.closed_before_moving)
        {
            options.push((
                "The motor starts".into(),
                Elevator {
                    moving: true,
                    ..self
                },
            ));
        }
        if self.moving {
            if called_here {
                options.push((
                    "The motor stops".into(),
                    Elevator {
                        moving: false,
                        ..self
                    },
                ));
            } else {
                let up = self.calls >> self.floor != 0;
                let floor = if up {
                    self.floor + 1
                } else {
                    self.floor.saturating_sub(1)
                };
                options.push((
                    format!("It reaches floor {floor}"),
                    Elevator { floor, ..self },
                ));
            }
        }
        if called_here && !self.door_open && (!self.moving || !checks.stopped_before_opening) {
            let calls = self.calls & !(1 << self.floor);
            options.push((
                "The door opens".into(),
                Elevator {
                    door_open: true,
                    calls,
                    ..self
                },
            ));
        }
        if self.door_open {
            options.push((
                "The door closes".into(),
                Elevator {
                    door_open: false,
                    ..self
                },
            ));
        }
        options
    }

    fn safe(self) -> bool {
        !(self.moving && self.door_open)
    }
}

/// Takes the checks that are on: "close stop", "close", "stop" or "".
pub fn explore(input: &str) -> String {
    let checks = Checks {
        closed_before_moving: input.contains("close"),
        stopped_before_opening: input.contains("stop"),
    };
    let start = Elevator {
        floor: 0,
        door_open: false,
        moving: false,
        calls: 0,
    };
    let mut seen: BTreeMap<Elevator, Option<(Elevator, String)>> = BTreeMap::from([(start, None)]);
    let mut queue = VecDeque::from([start]);
    let mut steps = 0;
    while let Some(state) = queue.pop_front() {
        if !state.safe() {
            // Walk back to the start to tell how it got here.
            let mut story = vec![];
            let mut now = state;
            while let Some((before, what)) = &seen[&now] {
                story.push(format!("{now}|{what}"));
                now = *before;
            }
            story.push(format!("{now}|The day begins"));
            story.reverse();
            return format!("unsafe {} {steps}\n{}", seen.len(), story.join("\n"));
        }
        for (what, next) in state.next(checks) {
            steps += 1;
            seen.entry(next).or_insert_with(|| {
                queue.push_back(next);
                Some((state, what))
            });
        }
    }
    format!("safe {} {steps}", seen.len())
}

labkit::text_demo!(explore);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_both_checks_every_situation_is_safe() {
        assert!(explore("close stop").starts_with("safe "));
    }

    #[test]
    fn each_missing_check_has_a_short_story() {
        for checks in ["close", "stop", ""] {
            let answer = explore(checks);
            assert!(answer.starts_with("unsafe "));
            assert!(answer.lines().last().unwrap().contains("open moving"));
        }
    }
}
