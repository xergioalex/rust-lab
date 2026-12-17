# Lesson 10 — lifetimes

Generic lifetimes, lifetime elision, struct lifetimes.

## What it teaches

- `'a` annotations: "the output reference lives no longer than the inputs".
- Lifetime elision rules (and why most signatures compile without annotation).
- Structs holding references must carry the lifetime (`Ex<'a>`).
- `'static`: data that lives for the whole program (string literals); owned `String` as the escape hatch.

## Run it

```sh
cargo run --bin 10_lifetimes
```

## What to notice

- The block around `string2` shows the dangling-reference trap: `result` borrows from `string2`, so using it after the block is a compile error, not a crash. Rust turns a whole class of bugs into compile errors.
- `uses_static(&'static str)` accepts literals but not a local `String` — `'static` is a *lower bound* on lifetime, not "no lifetime".

## Next

`11_error_handling`
