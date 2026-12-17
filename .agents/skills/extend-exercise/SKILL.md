---
name: extend-exercise
description: Scaffold the next step in a lesson exercise per its README goal
---

# Extend Exercise

## Goal

Add the next learning step to a lesson without breaking the curriculum flow.

## When to use

- A lesson README lists a goal not yet implemented in code
- A learner asks to "complete" or "extend" an exercise

## Steps

1. Read `src/NN_name/README.md` — the "What it teaches" section is the scope
   boundary.
2. Read the existing `.rs` source in that lesson crate.
3. Add the minimal code to achieve the README goal.
4. Do not import from other numbered lesson crates.
5. Run `make run MODULE=NN_name`, `cargo test --workspace`, `make lint`, and
   `make fmt-check`.
6. Update the README if the goal changed.

## Validation

- Lesson runs without error
- `cargo test --workspace` passes
- No cross-lesson imports added

## Notes

For capstone work in `projects/`, coordinate via `/dwp-create`.