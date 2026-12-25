## Three wishes

In 1986 Craig Reynolds asked himself how a flock works and wrote three rules. Do not crash. Fly like those around you. Do not end up alone. There is no leader and no plan, and even so the group turns as if it had one mind.

## A hundred million questions

If each of ten thousand birds looked at all the others, there would be a hundred million pairs per picture. Too many. The program first puts the birds in a grid, like seats in a theater, and each one only looks at its square and the ones around it.

## Why borrowing helps here

All the birds decide while looking at the **same photo** of the flock. The new positions go to another list, and at the end the lists change places. If somebody tried to modify the flock while others are reading it, Rust would not compile it. In this kind of program, that bug normally shows up as birds that drift to one side for no visible reason.

One simplification: a bird pays attention to at most forty neighbors. Real ones seem to follow about seven.
