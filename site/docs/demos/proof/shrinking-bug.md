## Tests you did not think of

A normal test says: "for this list, I expect that list". You only test what you imagined. A **property test** states a promise that must hold for every list and lets the computer try to break it.

## The useful part comes later

"It fails with these 27 numbers" does not help much. So the tester starts removing pieces and making numbers smaller, and keeps each version that still fails. It ends with something like `[1, 0]`, and then the bug is almost obvious.

## When the shrinker gets stuck

With the bug that forgets repeated numbers, the best answer would be `[0, 0]`. This tester changes one number at a time, and as soon as the pair stops being equal the bug disappears. So it stays at `[88, 88]`. It is still two numbers instead of 27.

## What it does not promise

A thousand good results are not a proof. They are a thousand good results.
