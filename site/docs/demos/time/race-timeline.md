## One thread, three requests

Three requests take 60, 140 and 220 milliseconds. One after the other they would take 420. Here a single thread handles them all, because waiting is not work.

## Three ways to wait

- `join!` waits for everyone.
- `select!` waits for the first and lets the rest go.
- `timeout` waits up to a limit.

## Cancelling is dropping

In Rust an unfinished task is a value, like a string or a guitar. If you stop holding it, it is destroyed and its `Drop` cleans up. That is all cancellation is, and you can see the exact millisecond in the recording.

There is a sharp edge. A task can only stop at an `await`, and it can stop at **any** `await`. If you cancel between "take the money" and "send the package", your data may end up halfway. People who write Rust servers learn this one the hard way.

The program uses Tokio, the most used async runtime. The next demo builds a tiny one.
