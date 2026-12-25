## Two old ideas

Almost all of them combine two tricks. **Point backwards**: "copy the 12 letters from 80 letters ago". And **short codes for frequent things**: an "e" deserves fewer bits than a "z". Brotli adds a dictionary with common words of the web, and that is why it wins with short texts.

## Counting repetitions

The first contestant is ten lines written by hand. It turns "aaaa" into "4 times a". With prose it **doubles** the size, because almost no letter is followed by itself. With one letter repeated a hundred times it wins with two bytes, and with two thousand it loses again. There is no best format without a text.

## Nobody beats noise

The noise has 2,000 letters chosen among 64, so each one carries 6 bits: 1,500 bytes. Three contestants land just above that limit and none goes past it. LZ4 saves nothing, because it only knows how to point backwards. If a program promises to make any file smaller, do not believe it.

## About the times

They are from the module in your browser, both ways, and each format runs with one setting. The original Zstandard, written in C, has many more levels and is faster. The version here is written entirely in Rust, and at the moment it only offers its simplest compression. This is not a race between formats. It is an invitation to look at how they think.
