# Lesson 15 — async / await

futures are lazy state machines; executors drive them.

## What it teaches

- `async fn` / `async { }` build a Future; **nothing runs until polled**.
- `Poll::Ready` vs `Poll::Pending`, and what `.await` desugars to.
- Why Wakers exist: notification vs spinning.
- What a real executor (tokio/smol) adds: multiplexing many futures + OS-level sleeping.
- A hand-written `block_on` (~20 lines) showing the executor contract is small.

## Run it

```sh
cargo run --bin 15_async_await
```

## What to notice

- The `[future body running]` line prints only after `block_on` — futures are lazy.
- The noop waker makes this executor spin; a real runtime parks the thread. Same API shape, different efficiency.

## Next

Start a project: `projects/todo` (the full CLI, built incrementally).
