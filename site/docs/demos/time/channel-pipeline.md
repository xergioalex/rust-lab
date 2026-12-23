## Three workers, two belts

One thread bakes, one decorates and one packs. They do not share anything. They pass each cake through a **channel**, and when a cake goes on the belt it changes owner: the baker cannot touch it any more.

## The slowest one rules

Decorating takes 40 milliseconds, so a cake leaves about every 40, whatever the others do. A longer belt does not make the factory faster. It only moves the waiting from the baker to the cakes.

## Why a short belt is good

Imagine a baker who never stops and a decorator who cannot keep up. With an endless belt, cakes pile up until the room is full. In a server, the room is your memory.

A belt with few places makes the fast one wait. This is called **backpressure**, and it is the difference between a server that slows down and one that falls.

The times come from a native run with real threads. In the browser this lab uses one thread.
