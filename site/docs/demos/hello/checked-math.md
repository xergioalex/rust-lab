## A box with a limit

Computers store numbers in boxes of fixed size. A `u8` holds 0 to 255. What is 200 + 100 in there? In C, for a box like this one, the answer is quietly 44. Bugs like that have broken games, banks and rockets.

## Rust asks you

- `checked_add` returns an `Option`: `None` when it does not fit.
- `wrapping_add` goes around on purpose. Random generators and hashes need it.
- `saturating_add` stops at the limit. Good for volumes and colors.

The name in the code tells the next reader what you wanted.

## The plain `+`, honestly

With an ordinary `+`, Rust panics on overflow while you develop. In a release build that check is **off** by default, and the number wraps around. You can turn it on, and this demo does: look at the last lines of `demos/Cargo.toml`. So Rust helps a lot here, but "Rust never overflows in silence" is not true.
