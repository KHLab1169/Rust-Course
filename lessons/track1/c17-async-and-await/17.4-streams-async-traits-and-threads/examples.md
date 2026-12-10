# Examples for 17.4

## Worked example: A stream of ticks, filtered and mapped

A stream produces values over time, the async version of an iterator, and StreamExt adds map, filter, take and friends. Under the hood every future implements the Future trait's poll method; Pin guarantees a future will not move in memory once polled, which self-referencing async code needs. Use threads for CPU-heavy work and async for many waits.

## Example 1: A stream of ticks, filtered and mapped

`unfold` built an endless stream where each value arrives after a short sleep; `filter`, `map` and `take(4)` work just like iterator adaptors, and `collect().await` gathered the results. The second part shows the basic loop, `while let Some(x) = stream.next().await`, the async counterpart of a `for` loop.

## Example 2: Writing a Future by hand

`poll` returned `Pending` three times, each time waking itself so the runtime polled again, then `Ready` with the result. This is the machinery `async fn` generates for you. `Box::pin` produced a `Pin<Box<dyn Future>>`, the usual way to store futures of different types behind one type.
