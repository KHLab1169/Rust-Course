# Spawned workers report back

Spawn five tasks with tokio::spawn that each send a message with their id after a random-ish delay (for example 50 ms times (5 - id)), and collect all five messages in the order they arrive.

## Hints

- Create the channel with mpsc::channel(10) and clone tx for each task.
- Drop the original tx after spawning so recv eventually returns None.
- Push each received message into a Vec and print it at the end.

## Explanation

Task 5 waits least, so it arrives first. Spawned tasks run independently and may run on different worker threads, which is why their futures must be Send.

## Checklist

- Spawn five tasks with tokio::spawn that each send a message with their id after a random-ish delay (for example 50 ms times (5 - id)), and collect all five messages in the order they arrive
- The task with the shortest delay arrives first
- The original sender is dropped, so the loop ends by itself
- cargo build shows no warnings
- cargo clippy has nothing to report
