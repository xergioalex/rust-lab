# Lesson 12 — smart pointers

Box, Rc, RefCell, Deref, Drop.

## What it teaches

- `Box<T>`: heap allocation and indirection — what makes recursive types finite.
- `Rc<T>`: shared ownership with a reference count (single-threaded only).
- `RefCell<T>`: interior mutability with *runtime* borrow checks.
- `Deref` coercion: `&Box<String>` → `&str` transparently.
- `Drop`: RAII cleanup, deterministic drop order.

## Run it

```sh
cargo run --bin 12_smart_pointers
```

## What to notice

- Drop order is deterministic and reverse-declaration: the guards print in exact order. Compare with GC languages where cleanup timing is unspecified.
- `Rc` is not `Send`: try sending it to a thread and the compiler refuses — that's the type system enforcing "single-threaded only" at compile time.

## Next

`13_concurrency`
