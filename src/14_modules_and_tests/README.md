# Lesson 14 — modules and tests

`mod`, `pub`, `use`, the lib/bin split, and Rust's three kinds of tests.

## What it teaches

- A package can hold a **library and a binary**: `src/lib.rs` is the library
  crate root, `src/main.rs` is a separate binary crate that uses the library
  like any external dependency (`use modules_and_tests_lib::...`).
- `pub mod geometry;` in `lib.rs` loads `src/geometry.rs` as a module; items
  are private by default and `pub` is the opt-in to the crate's public API.
- `pub use geometry::Shape;` re-exports a name at the crate root, flattening
  the public surface for callers.
- The three test locations, all run by one `cargo test`:
  1. **Unit tests** — `#[cfg(test)] mod tests` next to the code; they can see
     private items (`squared` in `geometry.rs`).
  2. **Integration tests** — `tests/integration.rs` links the library as an
     outside crate, so it can only touch the public API.
  3. **Doc tests** — the ```` ``` ```` example on `text::reverse_words` is
     compiled and run, so the documentation cannot silently rot.
- `#[should_panic(expected = "...")]` for asserting on invariant violations.

## Run it

```sh
cargo run --bin 14_modules_and_tests
# or
make run MODULE=14_modules_and_tests

cargo test -p lesson14_modules_and_tests   # unit + integration + doc tests
```

## What to notice

- The `cargo test` output has a section per test target: `unittests src/lib.rs`,
  `unittests src/main.rs` (empty — the binary is only a demo driver),
  `tests/integration.rs`, and `Doc-tests`.
- Try calling `geometry::squared` from `tests/integration.rs`: the compiler
  rejects it (`function squared is private`). The unit test inside
  `geometry.rs` calls it fine. That asymmetry is the module boundary at work.
- Break the example in the `reverse_words` doc comment and `cargo test` fails:
  examples in docs are real code.

## Next

`15_async_await` — what a `Future` really is, and a tiny executor to run one.
