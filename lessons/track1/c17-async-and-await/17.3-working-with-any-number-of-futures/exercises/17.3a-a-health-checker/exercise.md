# A health checker

Check five fake services concurrently with join_all; each check sleeps for a different time and returns Ok or Err. Wrap each check in a 150 ms timeout and print a status line per service.

## Hints

- async fn check(name: &str, ms: u64, healthy: bool) -> Result<(), String>
- Map each service to timeout(Duration::from_millis(150), check(...)).
- The result is Result<Result<(), String>, Elapsed>; match both layers.

## Explanation

The whole check takes about 150 ms no matter how many services there are, because the waits overlap and the slow one is cut off. This is the skeleton of a real monitoring or smoke-test tool.

## Checklist

- Check five fake services concurrently with join_all; each check sleeps for a different time and returns Ok or Err
- A healthy service, a failing one and a timed-out one each get a different line
- The whole run takes about 150 ms
- Wrap each check in a 150 ms timeout and print a status line per service
- cargo build shows no warnings
- cargo clippy has nothing to report
