## The two rules

At any moment, a value can have:

- any number of people **looking** at it (`&playlist`), or
- exactly one person **changing** it (`&mut playlist`).

Those two rules, together with ownership, are what people call the borrow checker.

## Why so strict?

Imagine you are reading a page and someone moves the shelf. Growing a list can do exactly that: if there is no room, it moves to a bigger place. Anyone still holding the old address reads garbage. In C and C++ this family of bugs has caused security holes for decades.

## A refusal is a conversation

Read the answers slowly. They show who borrowed, who tried to change, and where the borrow was still needed. The codes, such as `E0502`, have a long explanation: run `rustc --explain E0502`.

These verdicts are recordings. Each program was compiled by the real `rustc`, and nothing was edited.
