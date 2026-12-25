## A function that packs

A closure is a small function written in place that can use the values around it. To do that it takes them along, like luggage. In many languages you never find out what is in the suitcase. Rust tells you, and the size is right there: the program measured it with `size_of_val`.

## Three kinds of traveler

- `Fn` only **looks** at its luggage, so you can call it as many times as you like.
- `FnMut` **changes** it. You can call it many times, one after the other.
- `FnOnce` **gives it away**. After one call there is nothing left to give.

They come from the same rules as everything else: borrow, borrow to change, and own.

## Four bytes and twelve

In this browser an address takes 4 bytes, so looking at a name costs 4. Taking the name with you costs 12: an address, a length and a capacity. The letters stay where they were.
