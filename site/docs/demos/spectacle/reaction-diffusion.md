## Two substances

One is food and arrives everywhere, slowly. The other eats it, multiplies and dies. Both spread, but the food spreads **twice as fast**. That difference is the whole secret: where there is an eater it grows, and around it the food runs out, so nothing else can be born too close.

From there come spots, stripes and mazes. The only thing that changes between one skin and another is two numbers.

## From Turing to cats

Alan Turing proposed in 1952 that patterns like this could dress animals. For decades it was a beautiful idea with little proof. In 2021 a group that studied the skin of cats before birth found a gene, *Dkk4*, that marks the pattern before there is any color, in a process that works like this one. Their paper says it brings “molecular understanding to how the leopard got its spots”.

These equations are a well-known simplification, called Gray-Scott. They are not the chemistry of a cat.

## Tell the compiler the size

Each picture is 16 rounds over 80,640 places, and each place reads its eight neighbors. The first version checked every one of those reads. When we gave the compiler whole rows of a fixed size, with `as_chunks`, it could prove by itself that no read goes outside, and the time went down from 20 to 12 milliseconds. There is no `unsafe` in it.
