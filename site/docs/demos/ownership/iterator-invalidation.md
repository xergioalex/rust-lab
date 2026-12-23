## A loop that pulls its own rug

The program walks a list and adds a number to it on the way. The list has no room left, so it moves to a bigger place and frees the old one. The loop does not know and keeps reading memory that is no longer its own.

This is **undefined behavior**. The C++ program may print the right numbers for years and fail on the day it matters.

## To be fair to C++

C++ programmers know this bug well, and there are good tools for it. The second recording is one: AddressSanitizer finds it at once. But you have to run it, with the input that causes the problem. Some static analyzers and stricter standard library modes help too.

## The difference is when

Rust knows nothing special about lists and loops. It applies the rule of the borrow playground: while someone looks, nobody changes. The bug is refused before the program exists, for every possible input.
