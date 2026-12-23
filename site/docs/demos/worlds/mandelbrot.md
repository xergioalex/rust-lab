## One line

Take a point. Multiply it by itself, add the point, and do it again. Some points fly away and others stay forever. Paint the ones that stay in black, and the others by how long they took to leave. That is the whole recipe.

## Two at a time

Your processor has registers where two numbers of 64 bits fit side by side, and one instruction multiplies both. It is called **SIMD**. WebAssembly has it too, and Rust reaches it through `std::arch`.

The race shows how much it helps with the view you have now. The ideal would be twice as fast. It stays below, because a pair has to wait for its slower half, and near the coast the neighbors behave very differently.

Notice that the program gives **exactly the same picture** both ways. A test checks it bit by bit.

## Infinite, up to a point

The set goes on forever. The numbers do not: a number of 64 bits has about sixteen digits. After some ten million million times, two neighbor pixels become the same number and the picture breaks into squares. To go further you need larger numbers, which are much slower.
