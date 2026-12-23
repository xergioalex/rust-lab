## What just happened

You typed a name. The page turned it into bytes, wrote them into the memory of a small Rust program, and called one function. The program wrote its answer in that same memory, and the page read it. Nothing left your computer.

The program was compiled to **WebAssembly**, a format that every modern browser can run at close to native speed. This one is smaller than most photos.

## Letters are not bytes

Try `Jose` and then `José`. Both have four letters, but the second one weighs one byte more. Now try 🦀: one letter, four bytes.

Many languages hide this until it breaks something. Rust makes you say which one you want:

- `name.len()` counts bytes.
- `name.chars().count()` counts characters.

## Stopping on purpose

`assert!` checks a promise. When the promise is broken, the program **panics**: it stops right there and says why, with the file and the line. It does not go on with bad data.

After a panic this lab throws that copy of the program away and starts a clean one. That is why it works again with your next letter.
