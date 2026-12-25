## The assistant that never gets bored

Printing a struct field by field is dull work, and dull work is where mistakes live. `#[derive(Debug, PartialEq)]` asks the compiler to write it. The second recording shows the result, taken from the nightly version of Rust, which can print it.

## The exclamation mark

When you see `println!` or `vec!`, the `!` warns you: this is not a function, it is code that writes code. That is how `println!` can check your text and your values before the program runs.

## A tool with an edge

Our `menu!` invents a small language with arrows. It is fun, and it is also something the next person must learn. Macros make builds slower and can make errors harder to read. The usual advice is to try a function first.
