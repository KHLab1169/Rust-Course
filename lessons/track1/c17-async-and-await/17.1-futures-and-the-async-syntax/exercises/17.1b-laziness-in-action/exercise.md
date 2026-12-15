# Laziness in action

Create a future with an async block that prints "running", then show that the message only appears after you await it, and never appears if the future is dropped without being awaited.

## Hints

- let f = async { println!("running"); 42 };
- Print something before awaiting it.
- Make a second future and drop it with drop(g).

## Explanation

Unlike JavaScript promises, Rust futures do not start on their own. This is a frequent surprise; if a log line never appears, check that the future is actually awaited or spawned.

## Checklist

- Create a future with an async block that prints "running"
- A line printed before the await comes out before running
- Show that the message only appears after you await it, and never appears if the future is dropped without being awaited
- cargo clippy has nothing to report
