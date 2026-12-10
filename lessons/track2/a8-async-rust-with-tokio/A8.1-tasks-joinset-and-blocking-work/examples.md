# Examples for A8.1

## Worked example: A JoinSet of fetches and a blocking hash

JoinSet owns a group of tasks, hands back results as they finish, and aborts the rest when dropped. spawn_blocking moves blocking or CPU-heavy work to a separate thread pool so it cannot freeze the async workers. async-std and smol offer similar APIs; Tokio is the most widely used runtime, especially for networking.

## Example 1: A JoinSet of fetches and a blocking hash

Results came out of the JoinSet as each fetch finished (shortest URLs first, since delay depends on length), and the failing one was handled without disturbing the others. The CPU-heavy checksum ran on the blocking pool through `spawn_blocking`, so it never occupied one of the runtime's worker threads; the ticker task ran on those workers in the meantime.

## Example 2: What a blocking call does to other tasks

On a single-threaded runtime, `std::thread::sleep` froze the only worker thread, so the heartbeat task, due after 10 ms, could not run until the blocking call ended 200 ms later. On a multi-threaded runtime the damage is smaller but real. Use `tokio::time::sleep` or `spawn_blocking` instead.
