# Lesson 02 — types and functions

Scalars, compound types, functions, expressions.

## What it teaches

- Signed/unsigned integers, floats, bool; explicit `as` casts and what they lose.
- Debug-mode overflow panics vs `wrapping_add` when wrapping is intended.
- Tuples (mixed, fixed) vs arrays (homogeneous, fixed) vs indexing safety (`get`).
- Function signatures as types; trailing expression = return value.
- Blocks are expressions: `{ let w = 4; ... w * h }` has a value.

## Run it

```sh
cargo run --bin 02_types_and_functions
```

## What to notice

- Uncomment `let overflow: u8 = 255 + 1;` and run in debug mode: you get a panic with an explanation, not a wrong number. In `--release` mode the same line wraps silently — that is the documented contract, not a bug.
- `fizzbuzz` uses `match` on a tuple of remainders; lesson 03 goes deeper into patterns.

## Next

`03_control_flow`
