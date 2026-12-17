# Lesson 07 — enums and options

enum, Option, pattern matching, unwrap etiquette.

## What it teaches

- Enums with data per variant (tuple-like and struct-like): algebraic data types.
- `Option<T>` replaces null: `Some` / `None`, and `match` forces you to handle both.
- Exhaustiveness as a feature: add a variant and every `match` breaks until fixed.
- Fallback combinators: `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`.
- `?` on `Option` (early return), `if let`, `while let`, `matches!`.
- Enums as state machines (`State::tick`).

## Run it

```sh
cargo run --bin 07_enums_and_options
```

## What to notice

- Add a variant to `Message` and recompile: every `match` on `Message` fails with the exact missing arm listed. That is the exhaustiveness guarantee doing its job.
- `first_upper` uses `names.first()?` — one character of syntax replacing an if/return/None dance.

## Next

`08_collections`
