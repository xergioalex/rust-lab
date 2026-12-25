## The function that does not care

Read the signature of `sort`:

```rust
fn sort<T: Ord>(items: &mut [T], ...)
```

`T` is any type. `Ord` is a **trait**, a promise: "values of this type can be put in order". The function asks for nothing else, so it works for numbers, for words and for a card type invented for this page.

## The compiler makes copies for you

When you sort numbers and then cards, Rust compiles two versions of the function, each one made for its type. You write it once and pay nothing at run time for the abstraction. The price is paid elsewhere: longer builds and larger programs.

## Order for free

The `Card` type says `derive(Ord)`. The compiler writes the comparison, field by field: first the rank, then the suit. That is why 9♣ comes before 9♠.
