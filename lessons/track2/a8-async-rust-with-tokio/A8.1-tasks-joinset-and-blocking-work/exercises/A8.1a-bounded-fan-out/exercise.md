# Bounded fan-out

Process 50 jobs with a JoinSet, but never run more than 5 at once. Each job sleeps a little and returns its id squared; collect all results.

## Hints

- Spawn until set.len() reaches 5, then await join_next before spawning more.
- After the loop, drain the remaining tasks.
- Track the peak number of running tasks to prove the limit.

## Explanation

Bounding concurrency protects the services you call and your own memory. #[tokio::test] gives each test its own runtime.

## Checklist

- Process 50 jobs with a JoinSet, but never run more than 5 at once
- Each job sleeps a little and returns its id squared; collect all results
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
