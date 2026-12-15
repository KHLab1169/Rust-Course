# First async program

Create a Cargo project with Tokio, write async fn slow_add(a: u32, b: u32) -> u32 that sleeps 100 ms and returns the sum, and await it twice in main, printing the elapsed time.

## Hints

- cargo add tokio --features full
- Use tokio::time::sleep, never std::thread::sleep, inside async code.
- Awaiting one after the other takes about 200 ms in total.

## Explanation

std::thread::sleep would block the whole runtime thread, freezing every other task; tokio::time::sleep only pauses this task. The two calls run in sequence here because each await waits for its result before moving on.

## Checklist

- Create a Cargo project with Tokio, write async fn slow_add(a: u32, b: u32) -> u32 that sleeps 100 ms and returns the sum, and await it twice in main, printing the elapsed time
- The elapsed time is about 200 ms, because the calls are awaited one after the other
- It sleeps with tokio::time::sleep, not std::thread::sleep
- cargo build shows no warnings
- cargo clippy has nothing to report
