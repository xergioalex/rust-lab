# AGENTS.md — instructions for coding agents working in rust-lab

This repository is a **teaching lab**, not a product. Every file is read by a
human learner. Optimize for clarity over cleverness.

## Hard rules

1. **Zero third-party dependencies.** No entries in any `[dependencies]` table,
   ever. The lab is std-only and must build offline.
2. **Every lesson must compile and pass its tests.** Before finishing any change,
   run `cargo build --workspace && cargo test --workspace && make lint`.
   Do not leave the workspace red.
3. **English only.** Comments, docs, and READMEs are in English.
4. **No secrets, no network calls in lessons.** Anything that needs the network
   (the chat project) must bind to `127.0.0.1` and document how to run it.

## Structure

- `src/NN_name/` — lessons, one crate each. Package name is `lessonNN_name`
  (cargo forbids leading digits in package names); the `[[bin]]` name keeps the
  numeric form `NN_name` so `make run MODULE=NN_name` and
  `cargo run --bin NN_name` both work.
- `projects/` — mini-projects that combine several lessons.
- Workspace members are `src/*` and `projects/*`; adding a directory there is
  enough for cargo to pick it up.

## Adding a new lesson

1. Create `src/NN_name/Cargo.toml` by copying an existing one; set
   `[package] name = "lessonNN_name"` and keep the `[[bin]]` section with
   `name = "NN_name"`.
2. Write `src/NN_name/src/main.rs` with a module-level `//!` doc comment naming
   the lesson and the run command, dense inline teaching comments, and at least
   one runnable demonstration per concept.
3. Write `src/NN_name/README.md` with the fixed sections, in this order:
   title (`# Lesson NN — topic`), one-line topic, `## What it teaches`,
   `## Run it`, `## What to notice`, `## Next` (pointing at the next lesson).
4. Update the lesson table in the root `README.md`.
5. Verify: `make run MODULE=NN_name`, `cargo test --workspace`, `make lint`,
   `make fmt-check`.

## Style

- Teaching comments explain *why*, not just *what*; show the error the reader
  would otherwise hit (as a commented-out line) when it is instructive.
- Prefer small, named functions over one big `main`.
- `cargo fmt` before committing; CI runs `cargo fmt --check`,
  `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace`.

## Commands

```sh
make run MODULE=NN_name   # run one lesson
make test                 # cargo test --workspace
make lint                 # clippy, warnings are errors
make fmt / fmt-check      # rustfmt
```

Toolchain lives in `~/.cargo/bin`; shells may need `source ~/.cargo/env`.