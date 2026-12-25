## The famous interview question

Count up. Say "Fizz" for multiples of one number, "Buzz" for multiples of another, and "FizzBuzz" for both. It is easy to write and easy to get wrong: the usual bug is to check for Fizz first and never reach FizzBuzz.

## A table instead of a ladder

Most languages solve this with a ladder of `if` and `else`. Rust can ask both questions at once and look up the answer in a small table:

```rust
match (is_fizz, is_buzz) {
    (true, true) => ...
```

Two yes-or-no questions have four possible answers. `match` must cover all four. Delete one line and the program does not compile; the compiler even tells you which case is missing.

## Why it matters

In a toy this is cute. In a program with forty kinds of payment, someone adds a new kind one day, and the compiler points at every place that has to learn about it.
