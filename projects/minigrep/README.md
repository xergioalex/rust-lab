# Project: minigrep

A tiny `grep` clone — the classic from *The Rust Book*, restructured so the
interesting logic (matching) lives in pure, unit-tested functions and the IO
stays in a thin shell.

## What it teaches

- Separation of concerns: `matcher.rs` has zero IO; `main.rs` has zero matching rules.
- Argument parsing without a crate (flags before the query, files after).
- Recursive directory search with `fs::read_dir`, sorted for deterministic output;
  binary (non-UTF-8) files are skipped instead of aborting the search.
- grep-compatible exit codes: non-zero when nothing matched.
- Integration tests that spawn the *real* binary via `CARGO_BIN_EXE_*`.

## Run it

```sh
cargo run -p minigrep -- the src/            # search a directory recursively
cargo run -p minigrep -- -i -n fn src/      # case-insensitive, line numbers
echo "hello world" | cargo run -p minigrep -- hello   # stdin mode
cargo test -p minigrep                       # unit + integration tests
```

## What to notice

- `line_matches` is a pure function — that is why the tests are one-liners.
- stdin mode names the pseudo-file `<stdin>` so output stays grep-like.
- Try adding `-v` (invert match) or a `--count` flag; the parse loop in
  `matcher::parse_args` is the only place you need to touch.

## Next

`projects/chat` — the same CLI discipline, but now the program talks over TCP.