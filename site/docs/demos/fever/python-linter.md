## The whole tool

This is not a demonstration of Ruff. It is **Ruff**, the same crate that its command uses, at an exact version. Your browser downloads around three megabytes, once, and from then on it works without a network. We chose its usual rules and three more families: likely bugs, old syntax and code that can be simpler.

## Why it caused a small earthquake

Ruff says that it is between 10 and 100 times faster than the linters that came before it. The number changes with the project. What changed for people is another thing: a check that took a minute was done at the end, and one that takes less than a second is done with each save.

It also joined many tools in one. A part of the speed is Rust, and another part is reading each file **once** instead of once per tool.

## Safe and not so safe

Some fixes cannot change what the program does, like removing an import that nobody uses. Others depend on what you wanted. `def add(item, items=[])` creates one single list for all the calls, and it is almost always a mistake. But somebody could be counting on it. Ruff tells you, and leaves the decision to you.

## What we changed

We gave it a clock that does not move, because this laboratory does not let a module ask the browser for anything, not even for the time. Ruff only uses it to write reports that you will not see here.
