## The scary apostrophe

```rust
fn longer<'a>(left: &'a str, right: &'a str) -> &'a str
```

Read it as a sentence: "I will give you a view into one of these two texts, so keep both alive while you use it." That is all `'a` says. It is a label, not an order, and it disappears when the program is compiled.

## Why Rust needs to be told

The function returns the left text or the right one, and that depends on what you type. The compiler does not guess. With the label, it can check every place that calls the function and refuse the one that throws a text away too early.

## What you gain

The answer is not a new text. It is a position and a length inside the memory that already existed. A program that handles gigabytes of text this way copies almost nothing, and the compiler guarantees that no view outlives its text.

Most of the time you will not write lifetimes at all: Rust fills in the common cases.
