## The referee

Both corners run in this tab, on your computer. They take turns and change the order, there is one round to warm up, and what you see is the median of nine. If the two answers are not the same, the round does not count.

## Where Rust tends to win

In long arithmetic there is nothing to guess. WebAssembly arrives with its types decided, and the JavaScript engine has to discover them while it runs. But look at the difference. Modern engines compile JavaScript to machine code too, and it is not a hundred times. It is often less than two.

## Where JavaScript wins

In **Small talk** the work is tiny and the trip is long. WebAssembly does not know what a string is. For each sentence, the page turns the text into bytes, copies them into the memory of the module, calls it, copies the answer and turns it back into text. JavaScript does not travel.

It is the mistake of many first attempts: moving a small function to Rust and finding out that everything goes slower. Move the whole loop, not what is inside it.

In **Sorting**, your JavaScript calls a sort that the browser brings already compiled. It is not a race between two languages, but between two libraries. It is also what happens most in real life.

## The referee caught us

In the first version, Rust won in **Primes** with a wrong answer. In WebAssembly a `usize` has 32 bits, and `n * n` did not fit. In the final build Rust does not check that by default, so the number went around without a word. Our tests ran on a computer of 64 bits, where everything fits, and they passed.

The two answers were different, and that is how we found out. Now it uses `checked_mul`, and there is a test that runs the module itself.

## What a duel does not measure

How long it takes to write, how much it weighs, or how many mistakes appear in the third year. For a page, JavaScript is still the right answer almost always. This whole site uses it for everything that you touch, and Rust for what is computed.
