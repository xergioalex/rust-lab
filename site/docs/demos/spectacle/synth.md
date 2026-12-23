## Sound is a list

A speaker needs to know where to be, 44,100 times per second. That is all. This program fills that list with numbers between −1 and 1, and the browser only plays it. Rust never touches the speaker: it receives text and returns numbers.

## Three steps

1. **A wave** that repeats: 440 times per second is the A that orchestras use to tune. Its shape gives the color of the sound.
2. **A filter** that takes away the high part. The whistle makes it sing at the point where it closes. That is the voice of a lot of electronic music.
3. **An envelope** that says how the note is born, how it falls, what stays while you hold it and how it leaves. With the same wave, a short attack is a string and a long one is a breath.

Several voices, each a tiny bit out of tune, sound much larger than one.

## The corner that lies

A saw falls suddenly. That perfect corner contains sounds higher than the list can keep, and they come back as false notes that nobody wrote. The program rounds the corner a little, with a trick called PolyBLEP. Look at it very close, with the filter open.

## A test with ears

How do you test a sound? One test plays an A and counts how many times the wave goes up in half a second: 220, plus or minus one. Another plays 40 notes together, with everything at maximum, and checks that no number goes over the top.
