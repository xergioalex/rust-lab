use std::rc::Rc;
use std::thread;

fn main() {
    let shared = Rc::new(42);
    let copy = Rc::clone(&shared);
    thread::spawn(move || println!("{copy}")).join().unwrap();
    println!("{shared}");
}
