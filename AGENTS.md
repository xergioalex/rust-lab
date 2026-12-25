# AGENTS.md — instructions for coding agents working in rust-lab

This repository is a **teaching lab**, not a product. Every file is read by a
human learner. Optimize for clarity over cleverness.

## Hard rules

1. **Zero third-party dependencies in lessons and projects** (`src/`,
   `projects/`). No entries in any `[dependencies]` table, ever. They are
   std-only and must build offline. The website demos in `demos/` are a separate
   workspace and may use pinned crates.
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

- `demos/` — Rust for the website demos, compiled to WebAssembly. Separate Cargo
  workspace. `demos/labkit` holds what demos share.
- `site/` — the website: Astro, Svelte 5 and [Texuli](https://texuli.com).
  `site/kit/` is shared with a sibling lab for another language: keep it free of
  anything specific to Rust, and put the brand in `site/src/brand.ts`.

## Website rules

1. **Real Rust or a real recording.** Never imitate Rust in JavaScript. Every
   demo page says where its result comes from.
2. **Texuli for the whole interface.** Only what a demo draws may be custom.
3. **One idea per demo**, for a reader who does not know Rust.
4. Before finishing, run `pnpm verify` inside `site/`.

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

## Demo commands

Run them from `site/`. Docker is needed: every committed `.wasm` file comes from the pinned container in `toolchain/`. The container has no network. The first time, put `LAB_NET=1` before the command so that it can fetch the crates.

```bash
node scripts/build-demos.mjs hello-rust     # build one demo, or a whole wing
node scripts/build-demos.mjs --check        # rebuild all and compare byte for byte
node scripts/build-scenes.mjs [--check]     # the engines of the full-screen scenes (../scenes)
node scripts/posters.mjs [scene]            # photograph the scenes; needs `pnpm preview --port 4460`
node scripts/record.mjs ownership/moves     # record the real tools for a demo without a module
node scripts/verify-wing.mjs hello 8        # is the wing complete?
pnpm verify:catalog                         # the 60 demos, and does each module rebuild byte for byte?
node scripts/check-kit.mjs                  # can the twin lab still copy the kit?
pnpm exec playwright test                   # every page: screens, keyboard, accessibility, policy
```

`demos/probe` and `demos/probe-world` are not demos; they test the bridge. Demos stay in safe Rust: the `unsafe` code of the border lives in `demos/labkit`.

## Texts, numbers and pictures of the website

```bash
node scripts/check-claims.mjs     # every number of the front pages has a source in src/data/facts.json
node scripts/check-seo.mjs        # titles, pictures, structured data, links and Markdown twins
node scripts/generate-docs.mjs    # docs/DEMOS.md, docs/CREDITS.md and the table of the README
node scripts/lesson-output.mjs    # what each lesson prints; run it after changing a lesson
node scripts/licenses.mjs         # after changing the libraries of a demo
node scripts/og-images.mjs moves  # new pictures of a demo; needs a build first
```

A new page also needs its title and its description in `site/src/data/search.json`.
