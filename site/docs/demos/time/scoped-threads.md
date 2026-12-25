## The problem with letting go

When you start a thread and forget it, nobody knows how long it lives. If it borrowed something from you, that something may disappear first. Rust does not allow it.

## A room with one exit

`thread::scope` draws a room. Threads born inside cannot leave it, and the room does not close until all of them finish. Now the compiler can see that the list outlives them, and lending it is fine. No copies and no counting of owners.

The idea is known as **structured concurrency**, and other languages are adopting it too.

## Types with a passport

How did the compiler know that `Rc` cannot travel? Every type has, or lacks, a mark called `Send`: "can move to another thread". It is given automatically by looking at what the type is made of. `Rc` does not have it. `Arc`, its cousin that counts with atomics, does.
