## "Just split by commas"

Almost everyone has written that line, and it works until the file has `"Ciudad Real, vieja"`, a quote inside a quote or a line break inside a cell. The `csv` crate knows all those cases, so this program does not have to.

## What Rust adds

- **No garbage to collect.** 200,000 rows live in memory at once and are gone together at the end. Nothing stops halfway to clean.
- **Errors with an address.** A row with a missing cell is not a surprise twenty steps later. It is an error with a line number.
- **Iterators.** Each column is described in one pass, with the same style you saw in the sorting race.

## Your file stays here

The page reads the file with JavaScript and gives the bytes to the WebAssembly module, both on your computer. You can turn off your network and try again.

One honest detail: the filter runs again over all the rows with every letter you type. A real tool would keep an index. Here, brute force is fast enough, and that is a lesson too.
