## The day a pattern stopped the web

On July 2, 2019, one regular expression took Cloudflare down for 27 minutes, and a good part of the web with it. The pattern was correct. It was just terribly slow with certain texts.

## Why it happens

Many engines, JavaScript’s among them, try one way, step back and try another. In `^(a+)+$` there are many ways to cut a row of letters, and each new letter doubles them. With 30 letters there are more than 500 million.

## The other way

The `regex` crate walks through the text and carries all the possibilities at the same time. The time grows with the length of the text, not with the number of ways. That holds for any pattern, including one written by a stranger.

## The price

To keep that promise it does not support backreferences or looking around. Try `(a)\1` and it will tell you. And the engine is heavy: this is one of the largest modules in the lab, because it includes the Unicode tables that know what a letter is in every language.

JavaScript is not slow in general. With an ordinary pattern, its engine is excellent.
