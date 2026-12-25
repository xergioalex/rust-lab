## What is real and what is ours

The parser and the analysis of names are those of **Oxc**, the project behind Oxlint and the engine of Rolldown. We use them as libraries, at an exact version. Oxlint itself is not published as a library, so the eight rules here are ours. Each one is a few lines of `match`.

## How a linter sees

First the text becomes a tree. `if (a == 1)` is an `if` that contains a comparison, which contains a name and a number. A rule walks through that tree and looks for shapes.

Some rules need more. To know if somebody uses `receipt`, the program has to understand that a name inside a function is not the same as another one outside with equal letters. That is the second step.

## Why so many of these tools are in Rust

A linter looks at millions of small pieces, very quickly, and forgets them all at the end. Oxc puts the whole tree in one single region of memory, called an **arena**, and frees it in one stroke. In a language with a garbage collector you cannot decide that. In C you can, and nothing warns you if you keep a piece too long. Here the lifetime `'a` that you see everywhere in the code is that warning.
