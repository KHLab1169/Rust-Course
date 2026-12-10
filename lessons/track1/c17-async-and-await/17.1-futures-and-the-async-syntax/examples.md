# Examples for 17.1

## Worked example: Two async functions, awaited in order

An async fn returns a future, a value that describes work to do. Futures are lazy, so nothing runs until something awaits them. #[tokio::main] starts a runtime that drives the futures. Each .await is a point where the task can pause and let others run.

## Example 1: Two async functions, awaited in order

Creating the future printed nothing, because futures are lazy; the work started only at `.await`. Awaiting one after the other ran them sequentially, so the two 50 ms waits added up to about 100 ms. The elapsed time is rounded down to a multiple of 50 so the output is stable.

## Example 2: An async block, and the runtime driving it

`#[tokio::main]` is shorthand for this: build a runtime and `block_on` a future, which drives it to completion on the current thread. The function returning `impl Future` shows what `async fn` desugars to: an ordinary function returning a future built by an `async move` block.
