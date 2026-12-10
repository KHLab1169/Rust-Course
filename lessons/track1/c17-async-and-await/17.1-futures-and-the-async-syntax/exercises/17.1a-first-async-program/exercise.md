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
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
