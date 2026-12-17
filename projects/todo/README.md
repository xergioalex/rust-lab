# Project: todo

A small persistent task manager. The capstone that combines every lesson:
structs and enums (`task.rs`), serialization and error handling (`store.rs`),
CLI parsing (`main.rs`), and tests at three levels.

## What it teaches

- Domain modeling: a tiny `Task`/`Status` enum pair, kept private behind module boundaries.
- Persistence without dependencies: tab-separated lines with escaping, tolerant loading.
- Testable CLI: all logic in `run(args, path)`; `main` is a thin shell.
- Three test levels: unit tests per module + integration tests (`tests/cli.rs`).

## Run it

```sh
cargo run -p todo -- add "buy milk"
cargo run -p todo -- add "learn rust"
cargo run -p todo -- list
cargo run -p todo -- done 1
cargo run -p todo -- list
cargo run -p todo -- remove 2
cargo run -p todo -- clear
```

Storage defaults to `./todos.tsv`; override with `TODO_FILE=/path/to/file`.

## What to notice

- `Status::parse`/`as_str` keep the on-disk format and the in-memory enum in sync — one source of truth.
- `load` treats a missing file as empty state, but malformed lines are reported, not swallowed.
- Try corrupting `todos.tsv` by hand: the app degrades gracefully instead of crashing.

## Next

`projects/minigrep` — the same CLI muscle, pointed at text search.