## The rules

Break the wall and do not let the ball fall. The place where the ball touches the paddle decides where it goes. Every brick in a row, without touching the paddle, is worth more.

- **Rust** breaks with one hit.
- **Iron**, with a line, needs two.
- **unsafe**, with an exclamation mark, explodes and takes its neighbors with it.
- The dark ones never break.

Sometimes a gift falls: `Clone` makes three balls of each one, `Box` gives you more room, `Arc` is one more life and `sleep` slows time down.

## The game does not know the page

The whole game is in Rust: the physics, the walls, the luck. The page sends three numbers, 60 times per second, and receives a list of things to draw. It does not decide anything.

## Why it can play it again

There is no clock inside, and no luck from outside. The dice start from a number, and every step depends only on the previous one and on those three numbers. So to keep a game we do not record a video. We keep what you did, and the program does the rest again. At the end the page compares the two scores.

Many games use the same idea for replays, and some to play over the network.

## States that cannot mix

`Phase` is an enum: ready, playing, over or won. There is no way to be in two at once, and `match` obliges us to answer for each one. The brick `Iron(2)` carries how many hits it needs inside of it. No other brick has that number, because it would mean nothing there.

One test plays each wall alone until the end, so there is no wall that cannot be finished.
