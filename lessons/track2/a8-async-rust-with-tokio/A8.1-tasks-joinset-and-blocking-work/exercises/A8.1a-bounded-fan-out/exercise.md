# Bounded fan-out

Process 50 jobs with a JoinSet, but never run more than 5 at once. Each job sleeps a little and returns its id squared; collect all results.

The checks can't load Tokio, so here the loop works on a small trait, Jobs, that does what a JoinSet does. The tests pass in a fake that counts the running jobs. Then, in your own project, implement Jobs for a JoinSet with the real sleeping jobs.

Specification:
- trait Jobs, with spawn(id), running() and join_next(), is written for you.
- async fn run_bounded<J: Jobs>(set: &mut J, jobs: u64, limit: usize) -> Vec<u64> spawns the ids 0, 1, 2 and so on up to jobs - 1, with at most limit running at once, and returns every result, in any order.

Examples:
- With 4 jobs and a limit of 2, the results are 0, 1, 4 and 9 in some order, and never more than 2 jobs run at once.

Edge cases: with fewer jobs than the limit, all of them run at once. With 0 jobs the result is empty. limit is at least 1.

## Hints

- Before each spawn, wait with join_next().await while set.running() has reached the limit.
- After the loop, drain the jobs that are still running.
- In your project, track the peak number of running tasks to prove the limit.

## Explanation

Bounding concurrency protects the services you call and your own memory. #[tokio::test] gives each test its own runtime.

## Checklist

- In your project, 50 jobs run in a JoinSet, and each one sleeps a little and returns its id squared
- All 50 results are collected, including those still running when the loop ends
- The recorded peak is never above 5
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
