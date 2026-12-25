## Three ways to count

- **Bytes** are what the computer stores.
- **Characters** (`char` in Rust) are Unicode code points, the numbers that Unicode gives to letters, accents and emoji.
- **Symbols** are what a person sees. Unicode calls them grapheme clusters.

A plain `a` counts as one in all three. `ñ` is one symbol, one character and two bytes. The family 👨‍👩‍👧 is one symbol made of five characters, two of them invisible glue, and 18 bytes.

## Two ways to write é

Unicode can store `é` as one character or as an `e` followed by an accent. They look the same and are not equal. The third example shows both.

## What Rust does about it

A Rust `String` is always valid UTF-8, and `text[0]` does not compile: "the first one" is not clear until you say what you are counting. If you cut a string by bytes in the middle of a letter, the program panics instead of giving you half a letter.

The standard library counts bytes and characters. For symbols this demo uses a small crate, `unicode-segmentation`.
