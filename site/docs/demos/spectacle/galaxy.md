## Everything pulls on everything

Each star feels the weight of all the others. With 6,000 stars that is 36 million pulls per picture. On the computer where we built this, that takes 0.8 seconds. The version you see takes 7 milliseconds.

## Far away, a crowd is one

The trick is from 1986, by Josh Barnes and Piet Hut. Divide the sky into four squares, and each square into four more, until every star has its own. Each square remembers how much it weighs and where its center is.

Then, when a star looks at a distant square, it does not count its stars. It takes the whole square as a single heavy one. **Haste** says how large a square can look and still count as one. Low, it opens more squares and is more exact. High, it runs and makes mistakes.

A test compares the shortcut with the whole sum: with a haste of 0.7 the pull differs by less than 3%.

## A tree without pointers

In many languages each square would be an object with four links. Here all the squares live in one `Vec`, and a link is just a position in it. There is nothing to free one by one, neighbors are close in memory, and the borrow checker has nothing to object to. It is a very common way to write trees in Rust.

## What it is not

It is a drawing with real gravity, not astronomy: it is flat, it has thousands of stars and not billions, and there is no gas or dark matter.
