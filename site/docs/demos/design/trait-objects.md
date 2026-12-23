## Two ways to say "any shape"

**Static.** `total<S: Shape>` is a recipe. The compiler writes one version for squares and one for rectangles, and each call goes straight to its code. The two kinds have to live in separate lists.

**Dynamic.** `Box<dyn Shape>` is a shape whose kind is found out while the program runs. Each one carries a pointer to its functions. Everything fits in one list, and a new kind can arrive later.

## The honest cost

The dynamic version makes an extra jump per shape, and its shapes are spread around memory. More important, the compiler cannot see what is on the other side of the jump, so it cannot melt the work into a tight loop. In this race, made of millions of tiny operations, you will see it.

Now the other half: if each shape took a millisecond to draw, the jump would be invisible. Static code also has a price, because every copy makes the program larger and the build slower.

A good rule is to start with whichever is easier to read, and measure before changing it.
