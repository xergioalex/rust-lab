## Say it like you think it

"Of the numbers up to a limit, keep the multiples of three, square them and add them up." The chain in the code says the same thing in the same order. The loop below it says how: start at one, check, add, advance, stop.

## Where did the steps go?

It looks as if the chain should be slower, with all those small functions calling each other. But an iterator in Rust is lazy: nothing happens until someone asks for a result. The compiler then sees all the steps together and melts them into one loop. People call this a **zero-cost abstraction**: you do not pay for the nicer way of writing.

## Do not believe it, measure it

Press the button. Both versions take turns on your machine, and the page shows the median. Small differences go both ways and depend on your browser, so one race proves little. The point is that readable code does not start with a penalty.

The sum may pass the largest number a `u64` can hold, so both versions say `wrapping_add` out loud.
