# Lesson 09 — generics and traits

Generic functions/types, traits, bounds, impl blocks.

## What it teaches

- Generic functions and structs: monomorphised, zero-cost (not erased, not boxed).
- Trait definition, default methods, `impl Trait` in argument position.
- Trait bounds (`T: PartialOrd`), where-clauses, multiple bounds (`T: Clone + Debug`).
- Static dispatch (`impl Summary`) vs dynamic dispatch (`Box<dyn Summary>`).

## Run it

```sh
cargo run --bin 09_generics_and_traits
```

## What to notice

- `largest::<i32>` vs `largest::<char>` are two *different* functions in the compiled binary — that's monomorphisation. Compare with `Vec<Box<dyn Summary>>`, one code path, runtime vtable lookup.
- `notify(&impl Summary)` hides the generic parameter; expand it mentally to `fn notify<T: Summary>(item: &T)` when the signature gets complex.

## Next

`10_lifetimes`
