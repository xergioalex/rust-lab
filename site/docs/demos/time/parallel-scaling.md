## One word

With the Rayon library, `into_iter()` becomes `into_par_iter()` and the work spreads over your processor. The compiler checks that no two threads can hurt each other. That part is as good as it sounds.

## Then physics arrives

The first job is pure arithmetic, and with 8 threads it runs about 6 times faster. The second one reads a list much larger than the memory inside the processor. After two threads they are all queuing for the same thing, and 8 threads are no better than 4.

## The machine

An Intel Core i7-7700, with **4 cores and 8 threads**: each core handles two threads that share its parts. That is why going from 4 to 8 helps the arithmetic, and is not another doubling. Each figure is the median of 15 runs, and pointing at it shows the fastest and the slowest.

Your computer will give other numbers. The shape should be similar: threads help while there is work to share, and not when everyone is waiting for the same door.
