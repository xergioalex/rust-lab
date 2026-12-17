//! 15_async_await — futures are lazy state machines; executors drive them.
//!
//! Run me:  cargo run --bin 15_async_await
//!
//! This lab has ZERO third-party dependencies, so there is no tokio here.
//! Instead, this lesson builds a tiny block_on executor by hand so you can
//! see what a runtime actually does: poll futures until they are Ready.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::thread;
use std::time::{Duration, Instant};

// --- The Waker plumbing a real executor needs --------------------------------------
// A Waker tells a future "I was notified, poll me again". The simplest
// valid waker is a no-op: we drive futures by spinning with yield_now()
// instead of being woken. Real runtimes (tokio, smol) use a proper waker
// that parks the thread until notified — the API below is the same shape.

const NOOP_VTABLE: RawWakerVTable =
    RawWakerVTable::new(noop_clone, noop_wake, noop_wake, noop_drop);

unsafe fn noop_clone(_: *const ()) -> RawWaker {
    RawWaker::new(std::ptr::null(), &NOOP_VTABLE)
}
unsafe fn noop_wake(_: *const ()) {}
unsafe fn noop_drop(_: *const ()) {}

fn noop_waker() -> Waker {
    // SAFETY: the vtable functions above are no-ops and the data pointer
    // is null, so no aliasing or lifetime rules can be violated through it.
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &NOOP_VTABLE)) }
}

/// A minimal single-future executor: poll until Ready.
/// This is the entire conceptual core of `tokio::spawn().await` —
/// a real executor multiplexes MANY futures and sleeps efficiently.
fn block_on<F: Future>(mut fut: F) -> F::Output {
    let waker = noop_waker();
    let mut cx = Context::from_waker(&waker);
    // Safety: we never move `fut` after pinning it here, and the executor
    // lives in this stack frame. A real executor uses Pin properly and
    // enforces the contract structurally.
    let mut fut = unsafe { Pin::new_unchecked(&mut fut) };
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::yield_now(),
        }
    }
}

// --- 1. async fn returns a lazy Future ------------------------------------------
// Calling an async fn does NOT run its body: it builds a state machine
// (the "future") and returns it unpolled. Nothing prints until polled.
async fn compute_answer() -> u32 {
    println!("  [future body running]"); // prints only when polled
    42
}

// --- 2. A future that is Pending until another thread flips a flag ----------------
// This shows WHY wakers exist: a well-behaved executor parks the thread
// until notified instead of spinning. Our noop-waker executor spins; the
// shape of the code is identical.
async fn wait_for_flag(flag: Arc<AtomicBool>) -> &'static str {
    // A real runtime would register a waker and yield to the executor.
    // We simulate the wait with sleep — the polling contract is the lesson.
    while !flag.load(Ordering::Acquire) {
        thread::sleep(Duration::from_millis(10));
    }
    "flag is set"
}

fn main() {
    // --- Laziness: building a future does nothing -------------------------------------
    let future = compute_answer();
    println!("future built, body has NOT run yet");
    let answer = block_on(future);
    println!("block_on returned: {answer}");

    // --- Composition without a futures crate: manual poll of a ready future ------------
    let f = std::future::ready(7);
    assert_eq!(block_on(f), 7);
    println!("std::future::ready polled to Ready immediately");

    // --- Cross-thread coordination through an async-looking API --------------------------
    let flag = Arc::new(AtomicBool::new(false));
    let setter_flag = Arc::clone(&flag);
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        setter_flag.store(true, Ordering::Release);
    });
    let start = Instant::now();
    let msg = block_on(wait_for_flag(flag));
    println!("{msg} after {:?}", start.elapsed());

    // --- Where real async goes from here ------------------------------------------------
    // 1. `async { }` blocks and `async fn` compile to state machines; the
    //    compiler generates the Poll machinery for you.
    // 2. An executor (tokio, smol, glommio) stores many futures, polls them,
    //    and sleeps via the OS when all are Pending (epoll/kqueue/IOCP).
    // 3. `.await` is sugar for poll + register-waker + yield.
    // 4. Send bounds on futures are what make `spawn` possible: the future
    //    must be safe to move between worker threads.
    //
    // With zero dependencies we simulated the executor; the concepts
    // (lazy futures, polling, wakers, state machines) are exactly tokio's.
    println!("async lesson complete: futures are lazy, executors poll them");
}
