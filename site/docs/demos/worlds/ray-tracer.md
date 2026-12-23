## Backwards

A lamp sends light everywhere, and almost none of it reaches your eye. So the program starts from the eye. It sends a ray through each pixel, sees what it hits, bounces and goes on until it finds a light or gets tired after eight bounces.

## The noise is the method

When a ray hits chalk, it leaves in a random direction. One ray is a bad answer. The average of hundreds is a photo. That is why the picture is born dirty and becomes clean, and why the error is only cut in half with **four times** more rays.

At night the lamps are small and few rays find them by luck, so the noise takes much longer to leave. Professional programs aim some rays at the lamps on purpose. This one does not.

## Four materials, one match

Chalk, metal, glass and lamp are four cases of an enum. Each one says what happens to the ray, and `match` puts them together. The vectors are ours too: `Vec3` learns to add and multiply by implementing the traits `Add` and `Mul`.

It uses one thread. The same program with Rayon on your computer would use all of them, once each one has its own dice, and a graphics card would leave both behind.
