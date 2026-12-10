# Examples for 21.3

## Worked example: Drop for ThreadPool

Dropping the sender first is essential; otherwise the workers block in recv forever and join never returns. drain(..) moves each Worker out of the Vec so its JoinHandle can be consumed by join. In main, listener.incoming().take(2) stops after two requests so you can watch the shutdown messages.

## Example 1: Drop for ThreadPool shuts everything down cleanly

When the pool went out of scope, `Drop` took the sender out of its `Option` and dropped it, so each worker's `recv` returned an error once the queue was empty and its loop ended; then every worker was joined. All four requests, including the slow `/sleep`, completed before the program moved on: a graceful shutdown.

## Example 2: You can't move a field out of &mut self

`drop` gets `&mut self`, and moving `self.sender` out of a borrowed struct is not allowed: the compiler explains that the value is behind a mutable reference. Wrapping the field in an `Option` and calling `self.sender.take()` moves it out and leaves `None` in its place, which is exactly what the pool does.
