## Bugs you cannot type

A normal door object would have a field `is_open` and a check inside `open`, and a test for the check. Here `Door<Closed>` and `Door<Open>` are two different types. Only the closed one has `open`. Your editor will not even suggest it for the other.

## Ownership closes the circle

`open(self)` takes the door and returns a new one with a different type. Because the old one moved, nobody can keep using it. Many languages can have two types; what is hard to find is a language that takes the old one away from you.

## Where you meet it

Libraries use this for things that go wrong in expensive ways: a connection that must be configured before it is used, or a pin on a chip that is either an input or an output.

It is not free. The types get longer, the errors get stranger, and a state that depends on what a user does at run time does not fit. Then an ordinary enum is a better tool.
