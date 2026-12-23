## A dangerous job

Opening pictures sounds harmless. It is not: a photo arrives from a stranger, its format is complicated, and the code that reads it has been one of the favorite doors of attackers for decades. In 2023 a mistake in a library that opens WebP files forced Chrome, Firefox and many others to update in a hurry. It wrote outside its memory.

That is why browsers have been replacing some of these readers with Rust. An error in the logic is still possible. Writing outside its memory is not, as long as the code stays in safe Rust.

## The small file that asks for everything

A picture of a few bytes can say "I measure 65,535 by 65,535", and whoever believes it reserves gigabytes. Rust does not protect you from that by itself. Here the program sets a limit **before** opening, and a test tries it.

## What gets lost, for good

The photo is opened to pixels and saved again. On the way it loses the hidden notes of the camera, the place where you took it among them. The note that says "this side up" is obeyed before losing it.

It uses one thread and no special tricks, so a large photo takes a moment. Native tools are faster.
