## A number is not a percentage

`150` is a perfectly good number and a terrible discount. If every function takes plain numbers, every function has to remember to check them, and one will forget.

## One door

`Percent` is a number inside a box with one door, `new`. The door checks the range and returns a `Result`. The number inside is private, so there is no other way to build one. From then on, any function that receives a `Percent` knows that it is good, and has nothing to check.

`discounted` shows the benefit: it cannot fail, and its signature says so. The box itself weighs nothing: while running, a `Percent` is a single byte.

## How far it goes

Here the check happens while the program runs, once. Rust does not have a way to write "a number from 0 to 100" directly in the type and prove it while compiling. Other languages are exploring that road.
