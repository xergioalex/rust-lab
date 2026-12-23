## Five honest cases

“ripgrep is faster than grep” is true and says very little. In our recording it goes from five times faster to half as fast, with the same two programs, on the same computer.

The third runner is ours: a search tool of 30 lines of Rust. It is there so that you can see how much of the speed comes free with the language. In a folder it is **the slowest of the three**, and grep, in C and with decades of work, takes half its time. The language opens the door. Somebody still has to do the work.

## Two different tools

They do not do the same thing unless you ask them to. In a project, ripgrep skips what `.gitignore` says, the hidden files and the binaries. A good part of its success is that: it looks at less. In “The same rules” we took that away from it.

## The race that we had to repeat

In our first recording, grep read 167 megabytes in 2 milliseconds. Too good. The stopwatch was throwing the output away, and GNU grep notices: if nobody is going to read the answer, it stops at the first match. It is a brilliant idea, and it ruined our comparison. Now the output goes to a pipe and all of them work until the end. The five cases check that everyone finds the same number of lines.

When a number surprises you, it is usually the measurement.

## Repeat it

The script and the 30 lines are in the repository, and the container has the exact versions. Your numbers will be different. The order should not be.
