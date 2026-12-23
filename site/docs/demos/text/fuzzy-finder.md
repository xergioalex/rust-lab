## Fingers are not exact

When you look for a file in your editor you do not type its whole name. You type `goldrag` and expect `golden-dragon`. The letters must be in order, and there may be anything in between.

## The hard part is the order

Finding names that match is easy. Deciding which one goes first is the art. The matcher gives points: more if letters are together, more if they start a word, fewer for each hole. Then it looks for the **best way** to place your letters in each name, and that is a small optimization problem repeated ten thousand times per key.

## Real parts

The engine is `nucleo`, the one used by the Helix editor. We only wrote the list and the page. A project of this size in Rust usually looks like that: a few dozen lines of your own on top of a very good piece that someone else shared.
