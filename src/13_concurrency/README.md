# Lesson 13 — concurrency

Threads, channels, shared state, and the traits that make it legal.

## What it teaches

- `thread::scope` — scoped threads that borrow from the parent stack safely.
- `mpsc::channel` — message passing as the *primary* way to share data.
- `Arc<Mutex<T>>` — shared mutable state when you actually need it.
- `Send` / `Sync` — the marker traits that decide what crosses a thread boundary.
- `recv_timeout` — bounding how long a thread waits, instead of blocking forever.

## Run it

```sh
cargo run --bin 13_concurrency
# or: make run MODULE=13_concurrency
```

Expected output ends with `total after 8 threads x 1000 increments: 8000` —
exactly 8000, never more, never less. That number is the lesson.

## What to notice

- The counter section prints **exactly 8000**. Without the `Mutex` it would be
  a data race (UB); with a plain `i32` and no lock you would lose updates.
- `assert_send::<Rc<i32>>()` is commented out on purpose — uncomment it and
  the compiler rejects it: `Rc` is not `Send`. `Arc` is.
- `thread::scope` lets child threads borrow `data` without `Arc` at all;
  the scope join is implicit and compile-time enforced.
- The channel demo drops the last sender (`drop(tx)`) so the receiver's
  `for msg in rx` loop terminates — that is the only clean way to end it.

## Next

`14_modules_and_tests` — how a crate is split into modules, and how tests
live next to the code they test.
