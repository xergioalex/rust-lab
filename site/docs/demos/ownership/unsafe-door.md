## Why there is a door

Some things cannot be checked by a compiler: talking to hardware, calling a library written in C, or building the list type that everyone else will use safely. For that Rust has `unsafe`.

It does not turn the borrow checker off. It allows a few extra operations, such as following a raw pointer, and moves the responsibility to you.

## It is a signature

When something goes wrong with memory in a Rust program, you know where to look: the few blocks marked `unsafe`, and the code they rely on. In C and C++ the whole program is that block.

This lab does it too. The demos are safe Rust, and the code that passes data to your browser is `unsafe` and lives in one file, `demos/labkit/src/wasm.rs`.

## Miri, the lie detector

The third program compiles and prints a number that belongs to someone else. Miri, an official tool, interprets the program and stops at the line that breaks the promise. It only sees the paths that run, so it needs good tests.
