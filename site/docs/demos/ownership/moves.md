## The rule behind everything

In Rust every value has exactly one owner. When the owner goes away, the value is destroyed and its memory is given back. That single rule is why Rust needs no garbage collector and no manual `free`.

## Handing over

`luis = ana;` does not make two guitars. It **moves** the guitar: Luis has it and Ana does not. In a real program the compiler remembers this, and using `ana` afterwards is an error before the program ever runs.

In this page you can press the buttons in any order, so the compiler cannot know. The demo keeps each hand in an `Option` and `take` leaves `None` behind. It is the same idea, checked while it runs.

## Copies are said out loud

A copy costs time and memory, so you have to write `.clone()`. When you read Rust code, the expensive copies are in plain sight. Small values such as numbers are the exception: they are copied without asking.

## Watch the counters

However you play, the guitars given back never exceed the ones built. Nobody frees the same guitar twice, and none is forgotten.
