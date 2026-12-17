# Lesson 11 — error handling

Result, `?`, custom errors, panic vs Result.

## What it teaches

- `Result<T, E>` as the expected-failure channel; `panic!` as the invariant-violation channel.
- `?` operator: unwrap Ok, convert Err via `From`, return early.
- Custom error enums + `Display` + `std::error::Error` + `From<ParseIntError>` glue.
- Combinators: `map`, `map_err`, `ok`, `filter_map`, and `collect::<Result<Vec<_>, _>>()`.
- `fn main() -> Result<...>` as the top-level error strategy.

## Run it

```sh
cargo run --bin 11_error_handling
```

## What to notice

- `inputs.collect::<Result<Vec<_>, _>>()` short-circuits at the first `Err` — one line replacing a loop with early return. Compare with `filter_map(...ok())` which silently drops failures.
- The `From<ParseIntError> for AppError` impl is what lets `?` work across error types; without it, `?` would not compile at the conversion site.

## Next

`12_smart_pointers`
