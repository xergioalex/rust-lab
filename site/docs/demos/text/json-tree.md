## The usual way

In JavaScript, `JSON.parse` gives you something. You find out what it is when you use it, perhaps on another page and another day.

## The types are the form

Here the program describes a `Recipe` with a normal struct and adds `#[derive(Deserialize)]`. **Serde** writes the reader. If the text does not fit, there is no recipe, and there is an exact line and column.

Look at how many rules come for free from the types:

- `servings: u8` refuses 400, because it does not fit.
- `Difficulty` is an enum, so "deadly" is not a difficulty, and the error lists the good ones.
- `Option<String>` says that the notes may be missing.
- `deny_unknown_fields` catches the typo.

## What the types do not say

A recipe with zero servings passes. Zero fits in a `u8`. For that you need a type with its own door, like the one in "Values that cannot be wrong".

Serde is one of the reasons people give for staying with Rust. It is also one of the reasons their builds are slow, because all that code is generated and compiled.
