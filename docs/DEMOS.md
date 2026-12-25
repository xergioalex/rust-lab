# The demos

<!-- Written by site/scripts/generate-docs.mjs. Do not edit it by hand. -->

60 demos in 10 themes. “Live” runs Rust in your browser. “Recorded” shows what the real tools answered.

## Hello, Rust

The language in eight small surprises.

| Demo | Idea | Kind |
|---|---|---|
| [Hello, Rust](../demos/hello/hello-rust) | A Rust program can run inside a web page, and it knows that letters and bytes are not the same thing. | Live |
| [FizzBuzz with match](../demos/hello/fizzbuzz-match) | Rust reads your list of cases and refuses to compile if you forgot one. | Live |
| [Shapes as enums](../demos/hello/shapes-enums) | An enum in Rust is not a list of names: each variant carries exactly the data it needs. | Live |
| [Nothing is null](../demos/hello/option-result) | A value that may be missing has a different type, so you cannot forget to check. | Live |
| [The sorting race](../demos/hello/generics-traits) | One function sorts numbers, words and cards, because it only asks for one ability: being comparable. | Live |
| [Text is bytes](../demos/hello/utf8-explorer) | What you see as one symbol can be several characters, and each character can be several bytes. | Live |
| [Math that refuses to lie](../demos/hello/checked-math) | When a number does not fit, Rust makes you choose what should happen. | Live |
| [Loops that disappear](../demos/hello/iterators) | You can write what you want instead of how to do it, and the compiler turns it into a tight loop. | Live |

## The borrow checker, your strict friend

The idea that made Rust famous, and feared.

| Demo | Idea | Kind |
|---|---|---|
| [Who owns this?](../demos/ownership/moves) | Every value has one owner. Give it away and you no longer have it. | Live |
| [Borrow playground](../demos/ownership/borrow-playground) | Many can look, or one can change. Never both at once. | Recorded |
| [Lifetimes without fear](../demos/ownership/longer-view) | A lifetime does not make anything live longer. It only says who depends on whom. | Live |
| [Borrow a field, change its neighbor](../demos/ownership/field-borrows) | Rust knows that two fields are different places, but it does not look inside your methods. | Recorded |
| [Who turns off the lights?](../demos/ownership/drop-order) | Rust cleans up at a moment you can predict, even if you leave through the back door. | Live |
| [Box, Rc and the flat nobody can leave](../demos/ownership/smart-pointers) | Sometimes a value needs several owners. Rust lets you, and then the leak is yours. | Live |
| [The bug that cannot happen](../demos/ownership/iterator-invalidation) | The same mistake compiles without a warning in C++ and is refused in Rust. | Recorded |
| [The door marked unsafe](../demos/ownership/unsafe-door) | Rust lets you leave its protection, but you have to sign for it. | Recorded |

## Types that carry meaning

Mistakes that no longer compile.

| Demo | Idea | Kind |
|---|---|---|
| [Failures with names](../demos/design/typed-failures) | An error is not a message: it is a value that says exactly what went wrong and where. | Live |
| [Static or dynamic?](../demos/design/trait-objects) | Rust lets you choose when a type is decided: while compiling, or while running. | Live |
| [Functions with luggage](../demos/design/closures) | Rust knows what a function takes with it, and how many times it can be called. | Live |
| [Code that writes code](../demos/design/macros) | A macro runs while the program is being compiled and leaves ordinary code behind. | Recorded |
| [Values that cannot be wrong](../demos/design/refinement-types) | Check a value once, at the border, and let its type be the proof. | Live |

## Finding bugs before users do

Tests, fuzzers and tools that hunt for you.

| Demo | Idea | Kind |
|---|---|---|
| [From huge to tiny](../demos/proof/shrinking-bug) | Let the computer invent hundreds of tests, and then reduce the failure to something you can read. | Live |
| [Wolf, goat, cabbage](../demos/proof/river-crossing) | When there are few situations, a computer can visit all of them and be sure. | Live |
| [The elevator that must not open](../demos/proof/elevator-model) | Describe a machine in a few lines and ask the computer to look for a disaster. | Live |
| [A door that only opens once](../demos/proof/typestate) | Some mistakes do not need a test, because you cannot write them. | Recorded |

## Fearless concurrency

Many things at once, without stepping on each other.

| Demo | Idea | Kind |
|---|---|---|
| [The race that does not compile](../demos/time/data-race) | Two threads changing the same number is one of the hardest bugs there is. Rust refuses to build it. | Recorded |
| [Threads that come home](../demos/time/scoped-threads) | A thread can borrow your data if the compiler can see that it returns before the data goes away. | Recorded |
| [Factory line](../demos/time/channel-pipeline) | A belt with few places tells the fast worker to slow down. | Recorded |
| [Who finishes first?](../demos/time/race-timeline) | Cancelling is easy when stopping only means not asking again. | Recorded |
| [How far do 8 threads go?](../demos/time/parallel-scaling) | One changed word makes the loop parallel. Whether it gets faster depends on what the loop is waiting for. | Recorded |
| [Async from scratch](../demos/time/async-executor) | A task that waits is a value lying in a drawer. Somebody has to pick it up again. | Live |

## Text at full speed

Search, parse and highlight while you type.

| Demo | Idea | Kind |
|---|---|---|
| [CSV at full speed](../demos/text/csv-explorer) | Reading a spreadsheet file is easy until a comma appears inside a name. | Live |
| [Regex lab](../demos/text/regex-lab) | Some patterns can freeze a program for years. This engine promises that it will not happen. | Live |
| [Diff studio](../demos/text/diff-studio) | What is the smallest story that turns one text into the other? | Live |
| [Markdown, live](../demos/text/markdown-live) | Text from a stranger becomes a page, and the page stays yours. | Live |
| [Fuzzy finder](../demos/text/fuzzy-finder) | Type a few letters, in order and with holes, and find one name among ten thousand. | Live |
| [JSON with types](../demos/text/json-tree) | Say what you expect and let the types read the file. | Live |

## Data and media

Files, images and databases inside the browser.

| Demo | Idea | Kind |
|---|---|---|
| [SVG without a browser engine](../demos/data/svg-raster) | A drawing written as text becomes pixels, painted by Rust next to your browser. | Live |
| [Darkroom](../demos/data/image-darkroom) | Open a photo, change it and save it, without sending it to anyone. | Live |
| [Compression arena](../demos/data/compression-arena) | Five ways to say the same thing in less space. | Live |
| [Counting without counting](../demos/data/sketches) | How many different people came? You can answer with a few kilobytes and a small lie. | Live |
| [A SQLite rewritten in Rust](../demos/data/sqlite-in-rust) | A new database reads and writes the files of the most used one in the world. | Recorded |

## Worlds

Small universes that follow simple rules.

| Demo | Idea | Kind |
|---|---|---|
| [Infinite zoom](../demos/worlds/mandelbrot) | One line of arithmetic hides a coast that never ends, and the processor can walk it two points at a time. | Live |
| [A million cells](../demos/worlds/game-of-life) | Three rules, a million cells, and 64 of them live and die in a single operation. | Live |
| [Falling sand](../demos/worlds/falling-sand) | Seven materials, a few rules for each, and a world you want to set on fire. | Live |
| [Ten thousand birds](../demos/worlds/boids) | No bird knows the shape of the flock. Each one only looks at its neighbors. | Live |
| [Weekend ray tracer](../demos/worlds/ray-tracer) | Follow the light backwards, millions of times, and a photo appears out of the noise. | Live |

## Spectacle

Pixels, sound and games, one frame at a time.

| Demo | Idea | Kind |
|---|---|---|
| [Two galaxies collide](../demos/spectacle/galaxy) | Thousands of stars pull on each other, and a tree lets the program ignore almost all of them. | Live |
| [How the leopard got its spots](../demos/spectacle/reaction-diffusion) | Two substances, one that feeds and one that eats. Nobody draws the spots, and they appear. | Live |
| [A synthesizer in Rust](../demos/spectacle/synth) | A function that returns numbers. If you send 44,100 per second to a speaker, it is music. | Live |
| [Springs you can feel](../demos/spectacle/spring-lab) | Three numbers decide if a movement feels nervous, heavy or exact. | Live |
| [Oxide Breaker](../demos/spectacle/oxide-breaker) | A complete arcade game in Rust, that remembers your game and can play it again, step by step. | Live |

## Inside the fever

Who is rewriting what in Rust, and what it costs.

| Demo | Idea | Kind |
|---|---|---|
| [How we got here](../demos/fever/fever-map) | Twenty years between a broken elevator and half a million lines moved by machines. | Live |
| [The linter in your browser](../demos/fever/js-linter) | A real JavaScript parser, in Rust, reads your code as you type and nothing leaves your computer. | Live |
| [CSS through Rust](../demos/fever/css-compiler) | Write CSS from today and see what a browser from years ago would need. | Live |
| [Ruff, right here](../demos/fever/python-linter) | The Python linter that changed what people expect from one, with no Python and no installation. | Live |
| [grep against ripgrep](../demos/fever/ripgrep-race) | A tool from the seventies against one in Rust. One case is a beating, another is nearly a tie, and in one the old one wins. | Recorded |
| [Crime scene: buffer overflow](../demos/fever/memory-crime-scene) | A visitor says “hello” and swears that it has 90 letters. C believes it. | Live |
| [Rust vs JavaScript](../demos/fever/duel) | The same work in both corners, on your computer. JavaScript does not always lose. | Live |
| [Should you rewrite it in Rust?](../demos/fever/rewrite-calculator) | Six questions about your project and an honest answer. It usually says no. | Live |
