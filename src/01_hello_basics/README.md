# Lesson 01 — hello & basics

Printing, variables, shadowing, formatting.

## What it teaches

- `println!` is a macro with compile-time format-string checking.
- Variables are immutable by default; `mut` is the opt-in.
- **Shadowing** (`let x = ...` reusing a name) vs mutation (`mut`): shadowing can change the type, mutation cannot.
- `{}` (Display) vs `{:?}` (Debug) formatting.
- `const` items need an explicit type and cannot be shadowed.
- Functions return their trailing expression; "no value" is the unit type `()`.

## Run it

```sh
cargo run --bin 01_hello_basics
# or
make run MODULE=01_hello_basics
```

## What to notice

- Uncomment the `println!` that uses `language` after it was "used": you will not need to, because there is no use-after-move in this lesson — ownership arrives in lesson 04. Here the compiler simply warns about unused variables; Rust's warnings are suggestions, errors are law.
- Try `let hours = 90; let hours = hours % 24;` then `let hours = 1.5;` — shadowing allows the type change, `mut` would not.

## Next

`02_types_and_functions`
