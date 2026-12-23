## A very old puzzle

A farmer has to take a wolf, a goat and a cabbage across a river. The boat is small, and some of them cannot be left alone. People were already asking this more than a thousand years ago.

## Do not think, visit

Each traveler is on one side or the other, so there are only 16 situations. The program starts with everyone here, looks at every safe move, then at every move after that, and never visits a situation twice. The first time it finds everyone on the far side, that is the shortest way.

## The power of "impossible"

Add the third danger and there is no solution. A person would keep trying. The program can stop, because it has seen everything there is to see. This is called **model checking**, and engineers use the same idea to check protocols and chips.

The weak point is size. Four travelers make 16 situations, and forty would make a million million.
