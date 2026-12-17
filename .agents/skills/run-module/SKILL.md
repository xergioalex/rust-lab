---
name: run-module
description: Run a Rust Lab lesson binary and capture output for validation
---

# Run Module

## Goal

Execute a numbered lesson's binary and report success or failure.

## When to use

- Validating a lesson after changes
- Demonstrating output to a learner
- DWP validation gates that require a runnable binary

## Steps

1. Identify the lesson directory `src/NN_name` and its `[[bin]]` name from the
   root [README.md](../../README.md) lesson table.
2. Run: `make run MODULE=NN_name` (or `cargo run --bin NN_name`) from the repo
   root. Shell may need `source ~/.cargo/env` first.
3. For lessons that read stdin or take arguments, follow the lesson README's
   "Run it" section.
4. Report exit code and relevant stdout.

## Validation

Exit code 0 and output matches the lesson README's documented behavior.

## Notes

Prefer `cargo test --workspace` for lessons with tests; use this skill for
manual demonstration.