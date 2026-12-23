//! One guitar, three friends. A guitar has one owner at a time.

use std::cell::Cell;
use std::rc::Rc;

/// Counts how many guitars were built and how many were given back to memory.
#[derive(Default)]
struct Workshop {
    built: Cell<u32>,
    freed: Cell<u32>,
}

/// Not `Copy`: assigning a guitar moves it.
struct Guitar {
    workshop: Rc<Workshop>,
}

impl Guitar {
    fn build(workshop: &Rc<Workshop>) -> Self {
        workshop.built.set(workshop.built.get() + 1);
        Self {
            workshop: Rc::clone(workshop),
        }
    }
}

/// A copy is a second guitar, and someone has to ask for it.
impl Clone for Guitar {
    fn clone(&self) -> Self {
        Guitar::build(&self.workshop)
    }
}

/// Runs by itself when the owner lets the guitar go.
impl Drop for Guitar {
    fn drop(&mut self) {
        self.workshop.freed.set(self.workshop.freed.get() + 1);
    }
}

/// Replays "move 0 1", "clone 0 1" and "drop 1". Answers who has a guitar,
/// then how many were built and freed.
pub fn replay(input: &str) -> String {
    let workshop = Rc::new(Workshop::default());
    let mut friends: [Option<Guitar>; 3] = [Some(Guitar::build(&workshop)), None, None];

    for line in input.lines() {
        let mut words = line.split(' ');
        let action = words.next();
        let mut friend = || words.next()?.parse::<usize>().ok().filter(|i| *i < 3);
        match (action, friend(), friend()) {
            (Some("move"), Some(from), Some(to)) if from != to => {
                // `take` leaves `None` behind: the old owner has nothing now.
                if let Some(guitar) = friends[from].take() {
                    friends[to] = Some(guitar);
                }
            }
            (Some("clone"), Some(from), Some(to)) if from != to => {
                if let Some(guitar) = &friends[from] {
                    friends[to] = Some(guitar.clone());
                }
            }
            (Some("drop"), Some(from), None) => drop(friends[from].take()),
            _ => {}
        }
    }

    let hands = friends
        .each_ref()
        .map(|f| if f.is_some() { "guitar" } else { "empty" });
    format!(
        "{}\n{} {}",
        hands.join(" "),
        workshop.built.get(),
        workshop.freed.get()
    )
}

labkit::text_demo!(replay);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_leaves_the_old_owner_empty() {
        assert_eq!(replay("move 0 1"), "empty guitar empty\n1 0");
    }

    #[test]
    fn cloning_builds_a_second_one() {
        assert_eq!(replay("clone 0 2"), "guitar empty guitar\n2 0");
    }

    #[test]
    fn replacing_a_guitar_frees_the_old_one() {
        assert_eq!(replay("clone 0 1\nmove 0 1"), "empty guitar empty\n2 1");
    }

    #[test]
    fn nobody_frees_the_same_guitar_twice() {
        assert_eq!(replay("drop 0\ndrop 0"), "empty empty empty\n1 1");
    }
}
