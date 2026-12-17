//! 06_structs — defining, methods, associated functions, derive, update syntax.
//!
//! Run me:  cargo run --bin 06_structs

#![allow(unused)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct User {
    name: String,
    age: u8,
    active: bool,
}

impl User {
    /// Associated function (a "constructor"): no self, called as `User::new`.
    fn new(name: &str, age: u8) -> Self {
        Self {
            name: name.to_string(),
            age,
            active: true,
        }
    }

    /// Method with `&self`: read-only borrow of the receiver.
    fn describe(&self) -> String {
        format!(
            "{} ({}) is {}",
            self.name,
            self.age,
            if self.active { "active" } else { "inactive" }
        )
    }

    /// Method with `&mut self`: needs exclusive access to change state.
    fn deactivate(&mut self) {
        self.active = false;
    }

    /// Consuming method: takes `self` by value, ends the receiver's life.
    /// Useful to move fields out into another structure.
    fn into_summary(self) -> String {
        format!("summary of {}", self.name)
    }
}

fn main() {
    // --- Field init shorthand -------------------------------------------------
    let name = String::from("ada");
    let age = 36;
    let user = User {
        name, // shorthand: field name == variable name
        age,
        active: true,
    };
    // `name` was moved into the struct: using it again is a compile error.
    // println!("{name}"); // error

    println!("{}", user.describe());

    // --- Mutable method ------------------------------------------------------------
    let mut user2 = User::new("grace", 45);
    user2.deactivate();
    println!("{}", user2.describe());

    // --- Update syntax ------------------------------------------------------------------
    // `..` fills remaining fields from another value of the same type.
    // This MOVES the remaining fields out of `user2` (it is partially consumed).
    let guest = User {
        active: false,
        ..user2 // moves user2.name and user2.age into `guest`
    };
    // println!("{:?}", user2.name); // error: moved into guest

    // --- Tuple structs ----------------------------------------------------------------------
    struct Meters(f64);
    struct Feet(f64);
    let m = Meters(1.0);
    let f = Feet(m.0 * 3.28084);
    println!("1 m = {:.5} ft", f.0);

    // --- Unit-like struct as a marker type ---------------------------------------------------
    #[derive(Debug)]
    struct Admin; // no fields: a zero-sized type used for typing
    fn grant<T>(_admin: Admin, value: &T) -> &T {
        value // trust but verify: Admin is a phantom permission in real code
    }
    let secret = String::from("42");
    println!("granted view: {}", grant(Admin, &secret));

    // --- Derives ----------------------------------------------------------------------------
    // Debug (from derive) enables {:?}; Clone enables .clone();
    // PartialEq/Eq enable ==; Hash enables use in HashMap keys.
    let a = User::new("linus", 54);
    let b = a.clone();
    println!("a == b: {}", a == b);
    println!("a: {a:?}");
    println!("b into_summary: {}", b.into_summary()); // consumes b
}
