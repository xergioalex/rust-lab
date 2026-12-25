## A picture made of sentences

SVG says "a circle here, a gradient there". Somebody has to turn that into pixels: gradients, blurs, curves and patterns. Browsers do it with an enormous engine. `resvg` does it in Rust as a library that fits in this page.

## Why it matters

A server that makes social cards or a program that prints labels should not have to open a hidden browser for each picture. With a library, the same drawing also comes out **the same on every machine**.

## The comparison

The page paints the drawing twice and counts the pixels that disagree. A small part always does, mainly at the edges, because each engine decides in its own way how much of a pixel a curve covers. Neither is wrong.

## The hole

The word disappears because letters need fonts, and a module on its own cannot see the ones on your computer. `resvg` can write if you give it a font. We left it out to keep the module small, so here an honest hole is better than an invented letter.
