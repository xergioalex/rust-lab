//! 13_concurrency — threads, channels, mutex, Arc, scoped threads.
//!
//! Run me:  cargo run --bin 13_concurrency

use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // --- Scoped threads: the modern, safe way ------------------------------------
    // thread::scope guarantees borrowed data outlives the threads: the
    // compiler rejects joins that would dangle. No 'static required.
    let data = [1, 2, 3, 4]; // arrays work everywhere Vec does; no heap needed here
    thread::scope(|s| {
        for chunk in data.chunks(2) {
            let chunk = chunk.to_vec(); // own the slice per thread
            s.spawn(move || {
                let sum: i32 = chunk.iter().sum();
                println!("thread summed {chunk:?} = {sum}");
            });
        }
    }); // scope joins all threads here

    // --- Channels: message passing ------------------------------------------------
    // mpsc = multiple producer, single consumer. send() moves the value;
    // recv() blocks until a message arrives.
    let (tx, rx) = mpsc::channel();
    for i in 0..3 {
        let tx = tx.clone(); // clone the sender: multiple producers
        thread::spawn(move || {
            tx.send(format!("hello from thread {i}")).unwrap();
        });
    }
    drop(tx); // original sender dropped: rx knows when all senders are gone
    for msg in rx {
        println!("received: {msg}"); // iteration ends when all senders drop
    }

    // --- Mutex + Arc: shared state ---------------------------------------------------
    // Arc<T> is the thread-safe Rc: atomic reference count. Mutex<T> gives
    // exclusive access; .lock() returns a Result (poisoning) — handle it.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("final counter = {}", *counter.lock().unwrap()); // exactly 8000

    // --- send/sync marker traits ------------------------------------------------------------
    // The type system enforces concurrency: T: Send means "safe to move
    // across threads", T: Sync means "safe to share &T across threads".
    // Rc<RefCell<T>> is neither; Arc<Mutex<T>> is both. The compiler
    // checks every spawn/send site automatically.
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<Mutex<i32>>>();
    // assert_send::<std::rc::Rc<i32>>(); // would not compile: Rc is !Send

    // --- select!-style pattern without async ------------------------------------------------
    // rx.iter() blocks per message; recv_timeout avoids hanging forever.
    let (tx2, rx2) = mpsc::channel();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(10));
        tx2.send("slow message").unwrap();
    });
    match rx2.recv_timeout(Duration::from_secs(1)) {
        Ok(msg) => println!("got: {msg}"),
        Err(e) => println!("timeout/err: {e}"),
    }

    println!("concurrency demo complete: no data races, checked at compile time");
}
