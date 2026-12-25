## Looking for the shortest story

There are thousands of ways to turn one text into another. You could delete everything and write it again. A good diff looks for the way with the fewest changes, and that is the problem Eugene Myers solved in 1986. Git still uses his idea.

## Twice

The program compares lines first. Then, when two lines look like each other, it compares their words. That is why you see `10` underlined and not the whole sentence.

It never knows what the text **means**. If you move a line, it says "removed here, added there", because moving is not part of its vocabulary.

## A bug from another world

The first version of this demo passed all its tests and crashed in the browser: "time not implemented on this platform". The library looks at the clock in order not to take too long, and a WebAssembly module on its own has no clock. The solution was to call the version that takes no deadline.

Memory safety did not help here. The types did not know either. It was found by running the real module, which is why each demo in this lab is tested that way.
