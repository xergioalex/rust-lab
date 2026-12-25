# Security

This is a static website and a collection of small programs. It has no server of its own, no
accounts, no forms that send anything, no analytics and no cookies.

## What happens with what you type

- It stays in your browser. No demo sends it anywhere.
- Each program runs as WebAssembly inside a worker or a sealed module. The bridge refuses a module
  that asks the browser for anything (`imports` must be empty), so it has no door to the network,
  the page or your files.
- A worker that does not finish is cut after a few seconds, and after a crash the next run starts
  with clean memory.
- The big scenes run in the page and not in a worker, because they paint. Their modules have no
  `imports` either. The page writes your word in their memory, with a limit of letters, and what
  comes back are numbers for the graphics card, never HTML.
- One kind of answer enters the page as HTML: the one of “Markdown, live”. The program turns hostile
  text into plain text, and its tests hold the attacks. The second wall is the policy of the site
  (`Content-Security-Policy`), which does not run scripts written inside the page.
- The list of demos that you opened lives in `localStorage` and never leaves your computer.

## How it is built

- The committed `.wasm` files can be built again with the same bytes, inside a pinned container
  without network or privileges.
- The actions of GitHub are pinned by commit and only have permission to read.
- New versions of npm packages wait one day before they can enter (`minimumReleaseAge`).

## Known warnings on 2026-12-24

`pnpm audit` names `css-what` and `domutils`. They come with Astro, through the tool that shrinks
SVG files. They run only while the site is built, over our own files, and never reach the page.

The OSV database names four crates. None is in a module that runs in the browser:

- `tokio` 1.48 (unsound `AsyncFd`, which no demo uses) and `chrono` (no maintainer) come with recorded demos.
- `libsqlite3-sys` 0.35 is the original SQLite, used only to compare answers with the rewrite.
- `paste` (no maintainer) is a macro of the Python linter, and only runs while it compiles.

## Tell us about a problem

Open an issue in [xergioalex/rust-lab](https://github.com/xergioalex/rust-lab/issues). If explaining it in public would put
somebody in danger, say only that you found something, and we will look for a private way to talk.
