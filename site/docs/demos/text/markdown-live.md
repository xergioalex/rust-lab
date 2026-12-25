## A river of events

`pulldown-cmark` does not build a big tree. It produces a stream of small events: "a title starts", "text", "the title ends". Each one is a variant of an enum, and our program stands in the middle and changes what it does not like.

## Three rules at the border

1. **Raw HTML becomes text.** Whoever reads sees the tag, and the browser does not run it.
2. **Links need a known scheme**: `https`, `http`, `mailto` or an address inside the site. The rule is a list of what is allowed, because lists of what is forbidden always miss one, such as `java&#9;script:`.
3. **Images are only their description.** A remote image would tell another server that you were here.

It also lowers each title one level, because this page already has its own.

## What Rust did and did not do

Memory safety does nothing against an evil `<script>`. That is a matter of logic, and it is as easy to forget in Rust as anywhere else. What did help was the enum: raw HTML is a case with its own name, and it is hard to miss. The tests hold a dozen attacks.
