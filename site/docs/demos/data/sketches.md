## The expensive question

"How many visits?" needs one number. "How many **different** people?" seems to need the list of all of them. With a hundred million people that is a lot of memory, and you may want the answer per page, per day and per country.

## Rare numbers tell on you

Turn each person into a number that looks random. One of every two starts with a zero, one of every four with two, one of every thousand with ten. If the rarest one you have seen starts with ten zeros, about a thousand different people have passed. If the same person comes back, the number is the same and nothing changes.

One single observation can be very lucky, so the numbers are shared among many drawers and the results are averaged. That is **HyperLogLog**, and this program writes it in about thirty lines.

## A lie with a contract

The usual error is 1.04 divided by the square root of the number of drawers. With 1,024 drawers of one byte, about 3%. It is a typical error and not a maximum: about one time in three it is larger, and you can find those seeds.

Databases such as Redis and PostgreSQL extensions offer it. It is the right tool for "about two million visitors", and the wrong one for counting votes.
