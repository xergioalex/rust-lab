# Lesson 06 — structs

Defining, methods, associated functions, derive, update syntax.

## What it teaches

- Named-field structs; field init shorthand; move semantics on field init.
- Method receivers: `&self` (read), `&mut self` (mutate), `self` (consume).
- Associated functions as constructors (`User::new`).
- Struct update syntax `..base` — and that it *moves* the remaining fields.
- Tuple structs, unit-like marker structs, and what `#[derive]` buys you.

## Run it

```sh
cargo run --bin 06_structs
```

## What to notice

- `let guest = User { active: false, ..user2 };` consumes `user2`: after that, `user2.name` is a compile error. Update syntax is a move, not a copy.
- `grant(Admin, &secret)` shows the "phantom type as permission" pattern used across Rust APIs (e.g. `PhantomData`).

## Next

`07_enums_and_options`
