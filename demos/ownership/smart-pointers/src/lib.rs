//! A shared flat. It exists while someone still has a key.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

struct Flat {
    /// The flat keeps a list of its tenants. `RefCell` lets it change while shared.
    strong_list: RefCell<Vec<Rc<Tenant>>>,
    weak_list: RefCell<Vec<Weak<Tenant>>>,
    alive: Rc<Cell<bool>>,
}

/// `Box` has one owner: the suitcase leaves with its tenant.
struct Tenant {
    _suitcase: Box<[u8; 32]>,
    _key: Rc<Flat>,
}

impl Drop for Flat {
    fn drop(&mut self) {
        self.alive.set(false);
    }
}

/// Takes "strong 3" or "weak 3": how the flat remembers its tenants, and how
/// many move in. Answers the counts with everyone inside, and after they leave.
pub fn share(input: &str) -> String {
    let (memory, tenants) = input.split_once(' ').unwrap_or((input, "0"));
    let tenants = tenants.parse::<usize>().unwrap_or(0).min(8);
    let alive = Rc::new(Cell::new(true));

    let flat = Rc::new(Flat {
        strong_list: RefCell::default(),
        weak_list: RefCell::default(),
        alive: Rc::clone(&alive),
    });
    let mut people = Vec::new();
    for _ in 0..tenants {
        let tenant = Rc::new(Tenant {
            _suitcase: Box::new([0; 32]),
            _key: Rc::clone(&flat),
        });
        if memory == "strong" {
            flat.strong_list.borrow_mut().push(Rc::clone(&tenant));
        } else {
            flat.weak_list.borrow_mut().push(Rc::downgrade(&tenant));
        }
        people.push(tenant);
    }
    let inside = Rc::strong_count(&flat);

    let watcher = Rc::downgrade(&flat);
    drop(people);
    drop(flat);
    format!(
        "{inside}\n{}\n{}",
        watcher.strong_count(),
        if alive.get() { "leak" } else { "freed" }
    )
}

labkit::text_demo!(share);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_key_closes_the_flat() {
        assert_eq!(share("weak 3"), "4\n0\nfreed");
    }

    #[test]
    fn two_strong_links_in_a_circle_never_end() {
        assert_eq!(share("strong 3"), "4\n3\nleak");
        assert_eq!(share("strong 0"), "1\n0\nfreed");
    }
}
