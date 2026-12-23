## Not a duration, a force

Many animations say “go there in 300 milliseconds”. A spring does not know how long it will take. It knows where it is, how fast it goes and where it must arrive. That is why you can change your mind in the middle: the ball keeps its speed and turns, without a jump. Try it.

- **Stiffness** pulls toward the goal.
- **Friction** takes speed away.
- **Mass** makes it hard to start and hard to stop.

## The exact point

Between bouncing and dragging there is a border. It is at a friction of `2 × √(stiffness × mass)`. There the ball arrives as fast as possible without going past. The **balance** is your friction divided by that one, so the border is always 1.

## The same on every screen

A screen draws 60 times per second and another 144. If the physics moved once per picture, the spring would feel different on each. So the program divides time into steps of 1/480 of a second, and keeps what is left for the next picture. A test releases the same spring at 30 and at 120 pictures per second and compares them.

The curve below is not a formula. It is the same Rust module, run again with one ball.
