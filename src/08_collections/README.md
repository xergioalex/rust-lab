# Lesson 08 — collections

Vec, String, HashMap, iterators.

## What it teaches

- `Vec<T>`: push/extend, `.get()` (Option) vs indexing (panic), capacity vs len.
- `String` is a UTF-8 buffer: `len()` is bytes, `chars().count()` is characters.
- `HashMap` with the `entry` API (single-lookup insert-or-update); `BTreeMap` when you need sorted keys; `VecDeque` for queues.
- Iterator adaptors (`map`, `filter`, `collect`, `zip`, `enumerate`, `take`) — lazy until collected.

## Run it

```sh
cargo run --bin 08_collections
```

## What to notice

- `"héllo🦀".len()` is 8 bytes but 6 chars: UTF-8 makes byte length and character count diverge; index by chars, not bytes, when correctness matters.
- `*scores.entry(key).or_insert(0) += 1` — the `*` derefs the `&mut V` the entry API hands back; that line is the idiomatic "increment if present else insert".

## Next

`09_generics_and_traits`
