# Lesson 05 — borrowing

References, `&mut`, the borrow rules, slices.

## What it teaches

- Many immutable borrows **or** one mutable borrow — never both at once.
- Non-lexical lifetimes (NLL): a borrow ends where it is last *used*, not at the end of the scope.
- Slices `&[T]` and `&str` are views (pointer + length), not owners.
- Method receivers: `&self` reads, `&mut self` mutates, `self` consumes.
- `&T` is Copy (cheap to pass); `&mut T` is not (moving it transfers exclusivity).

## Run it

```sh
cargo run --bin 05_borrowing
```

## What to notice

- Uncomment `s.push_str("!")` while `r1`/`r2` are alive: the borrow checker explains *why* (it even prints the conflicting borrow's scope).
- `first_word` returns `&str` sliced from the input — the returned view borrows the input, which is why the signature needs no lifetime annotations yet (elision covers it; lesson 10 makes them explicit).

## Next

`06_structs`
