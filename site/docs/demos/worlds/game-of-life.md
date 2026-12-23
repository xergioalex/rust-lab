## Three rules

A cell with two neighbors stays as it is. With three, it lives. With any other number, it is empty. Nothing in those rules says "glider" or "gun", and even so they appear.

## 64 at a time

The obvious program keeps a number per cell and counts eight neighbors a million times. This one uses **one bit per cell**, so 64 cells fit in one number. Then it adds the neighbors with the pencil and paper method, carrying from one column to the next, using only AND, OR and XOR. Each of those operations works on 64 cells at once.

The whole world fits in 128 kilobytes. Painting it costs more than living it. Raise the generations per picture and look at how little the time grows.

## How do you trust that?

The clever version is hard to read, and that is a real price. That is why there is also a slow and obvious one in the tests. Both play the same game and must agree on every cell. When you write something clever, keep the simple one as a judge.
