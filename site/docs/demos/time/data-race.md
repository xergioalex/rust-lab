## The missing visits

Two people read "10" on the board at the same time. Each adds one and writes "11". Two visits, one count. That is a **data race**, and in C it is undefined behavior.

What makes it cruel is that it hides. With few visits the result is often right. It fails under load, in production, on someone else's machine.

The C program was compiled without optimization so that the three steps stay separate. With optimization the compiler may join the million additions into one, and the result can come out right by luck. The bug is still there.

## No special rule

Rust has nothing written about counters. "Only one can change it" is the same rule from the borrow playground, and it also holds between threads. That is why people say **fearless concurrency**.

## What it does not catch

A race for data is not every race. Two correct threads can still finish in an order you did not expect, or wait for each other forever. Rust lets you write those bugs.
