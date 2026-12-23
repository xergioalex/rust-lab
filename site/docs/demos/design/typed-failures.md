## "Something went wrong"

A text is fine for a person and useless for a program. If a function only returns "invalid input", whoever calls it has to search inside the text to decide what to do.

## A closed list of failures

`ConfigError` is an enum with five cases, and each one carries its evidence: the line, the key, the limit. The code that receives it can ask for more memory in one case and show line 2 in red in another. If a sixth case appears, `match` will point at every place that must learn about it.

## Errors with a past

"That is not a number" has an older error behind it, from the part of the standard library that reads numbers. `source()` keeps the link, so you can show the simple version to a visitor and the whole chain to whoever is on call at 3 a.m.

This takes more lines than throwing an exception. That is the price, and small libraries such as `thiserror` exist to pay less.
