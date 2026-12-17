//! 12_smart_pointers — Box, Rc, RefCell, Deref, Drop.
//!
//! Run me:  cargo run --bin 12_smart_pointers

#![allow(unused)]
use std::cell::RefCell;
use std::rc::Rc;

/// A type that implements Drop runs code when its owner goes out of
/// scope. This is RAII: file handles, locks, and guards all work this way.
struct ResourceGuard {
    name: &'static str,
}

impl Drop for ResourceGuard {
    fn drop(&mut self) {
        println!("Drop: releasing {}", self.name);
    }
}

fn main() {
    // --- Box: heap allocation, single owner -------------------------------------
    // Boxes give a recursive type a finite size: without Box, this type
    // would be infinitely large.
    let boxed = Box::new(5);
    println!("boxed = {boxed}");
    let nested = Box::new(Box::new(Box::new(1)));
    println!("triple boxed = {:?}", nested);

    // Recursive enum via Box: the classic linked list.
    enum List {
        Cons(i32, Box<List>),
        Nil,
    }
    use List::{Cons, Nil};
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("linked list built (no recursion limit issue: Box is indirection)");

    // --- Rc: shared ownership, single-threaded -----------------------------------
    // Rc<T> keeps a reference count; the value is dropped when the last
    // Rc dies. Rc is NOT Send: the compiler forbids sending it across
    // threads (that is Arc's job, lesson 13).
    let shared = Rc::new(String::from("shared"));
    let clone1 = Rc::clone(&shared);
    let clone2 = Rc::clone(&shared);
    println!("rc strong_count = {}", Rc::strong_count(&shared)); // 3

    // --- RefCell: interior mutability for single-threaded code ----------------------
    // RefCell moves borrow checking from compile time to runtime: it
    // panics on rule violations instead of failing to compile. Use when
    // the compiler's rules are too strict for a legitimate pattern
    // (observed value, mock, cycle breaking).
    let cell = RefCell::new(vec![1, 2, 3]);
    {
        let mut borrow = cell.borrow_mut();
        borrow.push(4);
        println!("inside borrow_mut: {borrow:?}");
    } // mutable borrow ends here
    println!("after scope: {:?}", cell.borrow());

    // Double borrow_mut panics at runtime — the price of interior mutability:
    // let a = cell.borrow_mut(); let b = cell.borrow_mut(); // panics!

    // --- Deref coercion ----------------------------------------------------------------
    // Any type implementing Deref can be used where &T is expected.
    // Box<T>, Rc<T>, &T all deref to their contents.
    fn takes_str(s: &str) {
        println!("takes_str got {} chars", s.len());
    }
    let owned = Box::new(String::from("deref me"));
    takes_str(&owned); // &Box<String> coerces to &str through two derefs

    // --- Drop order ----------------------------------------------------------------------
    // Guards drop in reverse declaration order; nested drops cascade.
    let _g1 = ResourceGuard { name: "first" };
    let _g2 = ResourceGuard { name: "second" };
    println!("inside main, guards alive");
    {
        let _g3 = ResourceGuard { name: "scoped" };
    } // _g3 drops here, before main ends
    println!("main ending: _g2 then _g1 drop");
    // _g2, _g1 drop at end of main

    // --- Rc cycle leak (the classic trap) ----------------------------------------------
    // Two Rcs pointing at each other never drop. Real code breaks cycles
    // with Weak or by storing Rc<RefCell<...>> carefully.
    {
        let node = Rc::new(RefCell::new(None::<Rc<RefCell<Node>>>));
        // node.borrow_mut().insert(Rc::clone(&node)); // would leak: cycle
        println!("Rc cycle demo: a cycle would leak here (left as exercise)");
    }

    struct Node {
        value: i32,
    }
    println!("Node defined for the cycle exercise above");
}
