# Examples for 17.2

## Worked example: join!, spawn and an async channel

join! polls both futures in the same task, so their waits overlap and the total is about one wait, not two. tokio::spawn hands a future to the runtime as its own task, which needs 'static data, hence async move. while let Some(v) = rx.recv().await ends when all senders are dropped, just like the thread channel.

## Example 1: join!, spawn and an async channel

`join!` ran the three fetches at once, so the whole thing took about as long as the slowest (80 ms), rounded down here for stable output. Spawned tasks ran independently and their handles returned their results. Two producer tasks sent into a bounded channel; once both finished and the original sender was dropped, `recv` returned `None` and the loop ended.

## Example 2: Spawned tasks must own what they use

A spawned task may outlive `main`'s local `names`, so borrowing it is refused, just like with threads; the compiler suggests an `async move` block. Adding `move` transfers ownership of the vector into the task.
