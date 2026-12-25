## Nobody is in charge

There is no physics here. Each grain looks at its neighbors and decides. Sand: "is there space below? and diagonally?". Water does the same and can also go sideways. The mountain, the splash and the fire that climbs are not written anywhere.

## The enum does the work

`Grain` is an enum, and some of its cases carry data: `Fire(40)` knows how long it will still burn. Add a new material and the compiler points at each `match` that must learn about it. In a program where every material meets every other, that help is worth a lot.

## Details that you notice

- Each picture is walked from the bottom up. From the top down, a grain would fall to the floor in one step.
- The direction changes with every picture. If it did not, the water would prefer one side.
- A mark says who has already moved, so nobody moves twice.

The first version of this demo had a fire that never spread while you held the button. The hand relit the same flame on each step and it never got its turn. Rules are easy to write and hard to imagine.
