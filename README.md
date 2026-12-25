# rust-lab

Why is everyone rewriting things in Rust? This lab lets you touch the answer, and then
teaches you to write it.

- **Six scenes** that fill the screen: a city that rewrites itself, a wall of memory that you can break,
  a data race with thousands of workers, a flock of starlings, a garbage collector and all of Don Quixote.
  Their engines are Rust without libraries.
- **A website** with <!-- count -->60<!-- /count --> small demos in Rust: real modules in your browser, or recordings of the
  real compiler. Each one has one idea, its code and an exercise to break it.
- **A course** with 15 lessons and three projects, with **zero third-party dependencies**:
  std only, offline-first.

It is an unofficial project, not affiliated with or endorsed by the Rust Foundation.

Each lesson is its own crate in `src/NN_name/` with a README that explains what
the code does and how to run it. Work through them in order; each one assumes
the previous.

Live at [rust.xergioalex.com](https://rust.xergioalex.com). The article: [Rust Fever](https://xergioalex.com/blog/the-rust-fever/) ([español](https://xergioalex.com/es/blog/the-rust-fever/)).

## Quick start

```sh
source ~/.cargo/env        # put cargo on PATH (once per shell)
cargo build --workspace     # build everything
cargo test --workspace      # run every test
make help                   # list the available shortcuts
```

Run any lesson:

```sh
make run MODULE=01_hello_basics
# or directly:
cargo run --bin 01_hello_basics
```

Run one project:

```sh
cargo run -p todo -- add "buy milk"
cargo run -p minigrep -- the src/
cargo run -p chat --bin chat-server -- 7878   # + a chat-client in another terminal
```

## Layout

```
Cargo.toml            workspace manifest (members: src/*, projects/*)
Makefile              run / test / lint / fmt shortcuts
src/NN_name/          lessons 01–15, one crate each
projects/             mini-projects that combine the lessons
demos/                Rust demos for the website, compiled to WebAssembly
scenes/               the engines of the six scenes, compiled to WebAssembly
site/                 the website (Astro, Svelte and Texuli)
```

## Lessons

| # | Crate | Topic |
|---|-------|-------|
| 01 | `01_hello_basics` | println!, variables, shadowing, formatting |
| 02 | `02_types_and_functions` | scalars, tuples, arrays, fn items, expressions |
| 03 | `03_control_flow` | if/let/while/loop, match guards, ranges |
| 04 | `04_ownership` | move semantics, Copy, clone, String vs &str |
| 05 | `05_borrowing` | &T vs &mut T, slices, NLL scopes |
| 06 | `06_structs` | methods, associated fns, update syntax, unit structs |
| 07 | `07_enums_and_options` | enum variants with data, Option, match exhaustiveness |
| 08 | `08_collections` | Vec, String, HashMap, iterator adaptors |
| 09 | `09_generics_and_traits` | generics, trait bounds, impl Trait, dyn Trait |
| 10 | `10_lifetimes` | lifetime annotations, elision, dangling references |
| 11 | `11_error_handling` | Result, custom errors, From, ? in main |
| 12 | `12_smart_pointers` | Box, Rc, RefCell, Drop, leak exercises |
| 13 | `13_concurrency` | threads, mpsc, Arc<Mutex>, Send/Sync |
| 14 | `14_modules_and_tests` | lib/bin split, pub boundaries, unit + integration tests |
| 15 | `15_async_await` | futures by hand: a 20-line block_on executor |

## Projects

| Project | What it combines |
|---------|------------------|
| `todo` | structs/enums, serialization, error handling, three-level tests |
| `minigrep` | pure logic vs IO separation, CLI parsing, binary integration tests |
| `chat` | TCP server/client, threads + channels + Arc<Mutex> in the wild |

## Website

<!-- demos -->
| Theme | Demos | Idea |
|---|---|---|
| Hello, Rust | 8 | The language in eight small surprises. |
| The borrow checker, your strict friend | 8 | The idea that made Rust famous, and feared. |
| Types that carry meaning | 5 | Mistakes that no longer compile. |
| Finding bugs before users do | 4 | Tests, fuzzers and tools that hunt for you. |
| Fearless concurrency | 6 | Many things at once, without stepping on each other. |
| Text at full speed | 6 | Search, parse and highlight while you type. |
| Data and media | 5 | Files, images and databases inside the browser. |
| Worlds | 5 | Small universes that follow simple rules. |
| Spectacle | 5 | Pixels, sound and games, one frame at a time. |
| Inside the fever | 8 | Who is rewriting what in Rust, and what it costs. |
<!-- /demos -->

You need Node 24 and pnpm to run it:

```sh
cd site
pnpm install
pnpm dev                    # http://localhost:4460
pnpm verify                 # lint, types, tests, build, claims and SEO
```

The `.wasm` files are in the repository, so you do not need Rust to see the site. To build
them again, use Docker and `node scripts/build-demos.mjs`: the result is the same, byte for byte.

- [All the demos](docs/DEMOS.md)
- [Libraries and licenses](docs/CREDITS.md)
- [Security](docs/SECURITY.md)
- [Questions that the site answers](docs/aeo/QUERIES.md)

## Conventions

- **Zero dependencies in lessons and projects.** They are `std`-only so the lab works offline
  and the compiler errors are the whole curriculum.
- Lessons are numbered `NN_name`; package names are `lessonNN_name` (cargo
  forbids leading digits in package names) while bin names keep the numeric form.
- Every lesson README follows the same sections: *What it teaches*, *Run it*,
  *What to notice*, *Next*.
- `make lint` runs clippy with `-D warnings`; CI enforces fmt + clippy + test.

## License

MIT — see [LICENSE](LICENSE). The libraries inside the demos keep their own licenses:
see [docs/CREDITS.md](docs/CREDITS.md).
