## An opinion that you can read

This is not science. It is one opinion, written as a `match`, where the first rule that fits decides. If you do not agree with it, change the order of the lines and run the tests.

## It says no

There are 810 possible combinations of answers. In 576 of them it says **no**, and only in 14 it says **yes**. A test keeps it that way: more than half have to be no.

The reasons that weigh the most:

- **If it waits, it will continue to wait.** A page that takes two seconds because of its database will take two seconds in Rust.
- **Without tests there is no rewrite, only a new program** that looks similar.
- **The knowledge is in the ugly lines.** Each strange `if` was a bug that somebody paid for. Joel Spolsky wrote about it in 2000.

## What does usually work

Android did not rewrite its old code. It decided that the **new** code would be in safe languages, and its share of memory mistakes went from 76% to 24% in five years, by its own count.

And many Python packages are Python on the outside, with one piece of Rust where it computes. It is less heroic, and it can be undone.
