## One cook, two pots

A good cook does not stare at the water. They leave the pot, look after something else, and come back when it boils. `await` is the word for "I am going to wait here; go and do something else".

## What the cook does

The program above is a complete async runtime in about a hundred lines:

1. Take a task from the queue and **poll** it: "can you go on?"
2. If it can, it runs until its next wait. If not, it returns `Pending` and goes back to the drawer.
3. When the time comes, an alarm **wakes** it, which only means putting it in the queue again.

The cook never goes around asking every pot. Count the times it looks at the pasta: once to start, and once for each alarm.

## Lazy by design

In Rust, calling an `async` function does nothing. It returns a value, and until someone polls it, not a single line runs. JavaScript starts at once. And Rust has no runtime of its own: you choose one, such as Tokio. It is more work at the beginning, and it is the reason why the same `async` works on a server and on a tiny chip.
