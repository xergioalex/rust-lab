# Lesson 04 — ownership

Move semantics, Copy vs Clone, String vs &str.

## What it teaches

- Every value has exactly one owner; assignment of a non-Copy type **moves** it.
- `Copy` types (integers, bools, chars, floats, tuples/arrays of them) copy on assignment and stay valid.
- `.clone()` is the explicit, visible deep copy for non-Copy types.
- Functions taking `String` by value consume the caller's value; taking `&str` borrows a view.
- Deref coercion: `&String` argument position accepts `&str`.

## Run it

```sh
cargo run --bin 04_ownership
```

## What to notice

- Uncomment `println!("{s1}")` after the move: the compiler error is the lesson — it even suggests the fix (`s2` is still valid, `s1` is gone).
- Compare `take_ownership(String::from(...))` (move in) with `print_view(&owned)` (borrow): the call sites tell you who owns the data afterwards.

## Next

`05_borrowing`
