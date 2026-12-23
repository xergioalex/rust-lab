## The oldest trick

The server repeats what you tell it, and you also say how long it is. If you say more than what you sent, it continues reading. After your word there is something else, because in memory there is always something else.

It has a famous name. In 2014, **Heartbleed** was exactly this mistake, inside the library that protected a large part of the web. It was two years old when it was found.

## Three servers

- **C** does what it was asked. The mistake is a line that is missing, and nothing obliges anybody to write it.
- **Rust**, in its simplest form, compares every index with the real length. It stops the program before it reads. The visitor can make the service fall, and that is also a problem.
- **Rust, careful**, uses `get`. It returns an `Option`, so the program does not compile until you say what happens when there is nothing.

Of the three, only the first one keeps it secret that something went wrong.

## The C is real

It is in `heartbeat.c`, and Clang compiles it to WebAssembly without a single warning. It can only read its own memory, never that of your browser. The user, the password and the card are invented.

If you write C, there are good defenses: compare the length, compile the tests with AddressSanitizer, and turn on the hardening of your compiler. The difference is in who has to remember.
