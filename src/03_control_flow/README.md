# Lesson 03 — control flow

if/else, loop/while/for, match, if let, patterns.

## What it teaches

- `if` is an expression: branches must produce the same type and the whole thing can be bound.
- `loop` returns a value via `break <expr>`.
- `for` + iterators is the idiomatic loop; `while` is for condition-driven loops.
- `match` is exhaustive: or-patterns (`301 | 302`), range patterns (`500..=599`), catch-all `_`.
- Patterns bind: `Shape::Rect(w, h)` destructures while matching.
- `if let` for single-variant interest; match guards `(a, b) if a == b`.

## Run it

```sh
cargo run --bin 03_control_flow
```

## What to notice

- Delete the `_ =>` arm in the status `match` and the compiler refuses to build, listing the uncovered values. That exhaustiveness check is the feature.
- `loop { break value }` — the loop *is* the expression that produces the value.

## Next

`04_ownership`
