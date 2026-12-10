# Recap: Async and await

## Summary

- async fn and async blocks produce futures, which are lazy until awaited or spawned.
- A runtime such as Tokio drives futures; #[tokio::main] starts one.
- join! runs futures concurrently in one task; tokio::spawn makes independent tasks; async channels pass messages.
- join_all waits for many futures, select! races them and cancels the losers, timeout adds a deadline.
- Streams are asynchronous iterators processed with StreamExt.
- Async suits many waits; threads suit CPU-heavy parallel work; spawn_blocking bridges the two.

## Functions

| Call | What it does |
| --- | --- |
| async fn / async { } | Define asynchronous code that returns a future. |
| fut.await | Wait for a future inside async code. |
| #[tokio::main] | Start a Tokio runtime for main. |
| tokio::join!(a, b) | Await several futures concurrently. |
| tokio::spawn(async move { }) | Run a future as its own task. |
| tokio::select! { } | Take whichever future finishes first. |
| tokio::time::timeout(d, fut) | Give a future a deadline. |
| futures::future::join_all(iter) | Await a list of futures. |
| StreamExt::next().await | Get the next value from a stream. |

## Next

Chapter 18 looks at how Rust supports object-oriented ideas with traits and trait objects.
