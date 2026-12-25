## Why would anyone do that?

SQLite is probably the most used database there is. It lives in your phone, in your browser and in many cars. It is written in C, it is very good, and it has a legendary collection of tests.

Its authors explain why they stay in C: it is fast, it is everywhere, and it is stable. They also say that they would consider Rust if some conditions were met, and that is worth reading whole.

## And even so

**Turso** starts from zero in Rust. Its reasons are not only about memory: they want asynchronous reading, and a project that accepts code from anyone, which SQLite does not. They keep the same file format, so you can go in and also come back.

## Should you use it?

The version recorded here is 0.8, and a number that begins with zero is a promise that things will change. For a serious project today, SQLite is the reasonable choice. This demo is here because it shows the fever at its most ambitious: somebody rewriting the piece that seemed impossible to replace.

A rewrite is easy to start. The tests, the strange cases and twenty-five years of trust are the hard part.
