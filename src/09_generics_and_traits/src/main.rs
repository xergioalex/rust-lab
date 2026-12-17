//! 09_generics_and_traits — generic functions/types, traits, bounds, impl blocks.
//!
//! Run me:  cargo run --bin 09_generics_and_traits

/// A generic function: `T` is a type parameter chosen at each call site.
/// Monomorphisation means zero runtime cost — this is not boxing or dyn.
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}

/// Generic struct: the type parameter is stored, not erased.
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T: std::fmt::Debug> Point<T> {
    /// `impl<T>` block: methods available for every T.
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    /// Constrained impl: only types implementing Debug can be printed.
    fn debug_print(&self) {
        println!("Point {{ x: {:?}, y: {:?} }}", self.x, self.y);
    }
}

/// Trait: a contract. Implement it and your type joins the club.
trait Summary {
    /// Required method.
    fn summarize(&self) -> String;

    /// Default method: callers get it free unless overridden.
    fn read_aloud(&self) {
        println!("(default reading) {}", self.summarize());
    }
}

struct Article {
    headline: String,
    author: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("'{}' by {}", self.headline, self.author)
    }
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

/// Trait bound in argument position: any T that can be summarized.
/// `impl Summary` in argument position is syntactic sugar for `<T: Summary>`.
fn notify(item: &impl Summary) {
    item.read_aloud();
}

/// Where-clause style: bounds on a whole impl block.
struct Pair<T>
where
    T: Clone + std::fmt::Debug,
{
    a: T,
    b: T,
}

impl<T> Pair<T>
where
    T: Clone + std::fmt::Debug,
{
    fn swap(&mut self) {
        std::mem::swap(&mut self.a, &mut self.b);
    }
}

fn main() {
    // --- Generics in action -------------------------------------------------
    let numbers = [1, 5, 3];
    println!("largest number: {}", largest(&numbers));
    let chars = ['a', 'z', 'm'];
    println!("largest char: {}", largest(&chars)); // PartialOrd works for chars too

    let p = Point::new(1, 2);
    p.debug_print();
    let p_float = Point::new(1.5, 2.5);
    p_float.debug_print();

    // --- Traits as contracts ----------------------------------------------------
    let article = Article {
        headline: String::from("Rust for the impatient"),
        author: String::from("you"),
    };
    let tweet = Tweet {
        username: String::from("rustacean"),
        content: String::from("ownership is a superpower"),
    };
    notify(&article);
    notify(&tweet); // same function, two types: static dispatch

    // --- Trait objects: dynamic dispatch -----------------------------------------
    // `&dyn Summary` is a fat pointer (data + vtable): runtime dispatch,
    // heterogeneous collections become possible.
    let summaries: Vec<Box<dyn Summary>> = vec![Box::new(article), Box::new(tweet)];
    for s in &summaries {
        println!("{}", s.summarize());
    }

    // --- Where clauses and multiple bounds ------------------------------------------
    let mut pair = Pair { a: 1, b: 2 };
    pair.swap();
    println!("pair after swap: a={:?} b={:?}", pair.a, pair.b);

    // --- The marker traits you'll meet everywhere ------------------------------------
    // Copy, Clone, Debug, PartialEq, Eq, Hash, Send, Sync, Sized, 'static...
    // They are all just traits; deriving fills in the obvious ones.
    fn print_if_debug<T: std::fmt::Debug>(t: &T) {
        println!("debug: {t:?}");
    }
    print_if_debug(&p);
}
