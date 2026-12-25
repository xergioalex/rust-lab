## One type, several forms

A circle needs a radius. A rectangle needs a width and a height. In many languages you would write one class with all the fields and hope nobody asks a circle for its height.

A Rust `enum` says it exactly: a `Shape` is **one** of these, and each one brings its own data. There is no empty field to forget about.

## Opening the box

To use the data you have to say which form you are looking at. That is what `match` does in `area` and in `path`: it opens the box and gives you the right names, `radius` in one arm, `width` and `height` in another.

## The page draws, Rust decides

Rust sends back the area and the outline of the shape. The page only paints it. Add a hexagon to the enum and the compiler will ask you for its area and its outline before it lets you continue.
