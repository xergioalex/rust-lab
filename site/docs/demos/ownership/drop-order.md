## Cleaning up without being asked

Each lamp in this program knows how to turn itself off: that is its `Drop`. Nobody calls it. Rust runs it when the owner of the lamp goes away, which normally is the closing brace `}`.

The order is fixed: **the last one in is the first one out**. If the bedroom was built using something from the kitchen, the kitchen is still there when the bedroom closes.

## The back door

"Leave early" has a `return` in the middle. In many languages this is where the light stays on: the cleaning code was at the end and nobody got there. Here the compiler puts the cleaning on every way out.

## Not only memory

Lamps are a toy, but files, network connections and locks work the same way. They close when their owner goes away. A garbage collector also frees memory, at a moment it chooses. This happens at a moment **you** can point at with your finger.
