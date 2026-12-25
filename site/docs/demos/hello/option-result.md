## The missing value

Many languages let any value be `null`, and you find out when the program falls over. Tony Hoare, who introduced null references in 1965, later called them his billion-dollar mistake.

Safe Rust has no null. If something may be missing, its type is `Option`: either `Some(value)` or `None`. The note in this order is one. You cannot print it as text until you say what to do when it is not there.

## Errors are values too

A function that can fail returns `Result`: `Ok` with the answer or `Err` with the reason. The reasons here are a normal enum, so each one has a name and the page can treat them differently.

## The little question mark

Look for `?` in the code. It means: if this went wrong, stop here and hand the problem to whoever called me. It keeps the happy path readable without hiding that things can fail.
