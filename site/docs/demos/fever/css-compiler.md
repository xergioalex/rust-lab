## A translator

A browser does not complain about CSS that it does not know. It ignores that line, and your page looks different. A tool like this one knows what each version understands and writes the same thing with older words: a nested rule becomes two rules, and a modern color becomes the nearest one that existed.

## The real tool

This is **Lightning CSS**, called as a library at an exact version, and compiled by us so that it asks nothing from your browser. Vite uses it, and so the site that led you here does too.

It understands every value. For that reason it can say that `0px` is `0`, and that `#ff0000` is shorter as `red`. A tool that only looks for text could not do that without breaking something sooner or later.

## A detail that we did not expect

One of its libraries asks for random numbers, to protect its tables against attacks. WebAssembly has no luck of its own, so the module refused to compile. We gave it a fixed number. In a server that would be a bad idea. In a page that only reads your own text, nobody is attacking.
