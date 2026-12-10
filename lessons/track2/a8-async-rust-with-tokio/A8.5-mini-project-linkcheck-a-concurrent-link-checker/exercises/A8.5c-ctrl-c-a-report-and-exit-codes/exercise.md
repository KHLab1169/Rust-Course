# Ctrl+C, a report and exit codes

Stop cleanly on Ctrl+C: a watch channel carries a stop flag that workers check before starting each URL. Checks in flight finish, unstarted URLs are reported as skipped, and the process exits with 0 (all good), 1 (broken links) or 2 (interrupted). Test the stop logic with paused time.

## Hints

- let (tx, rx) = watch::channel(false); spawn a task that awaits tokio::signal::ctrl_c() and then sends true.
- Workers pull from a shared iterator and check *stop.borrow() before each new URL.
- Test with paused time: start the run, sleep 250 ms of virtual time, send true, and count Checked versus Skipped.

## Explanation

The watch channel holds only the latest value, which is exactly what a stop flag needs, and borrow() is a cheap check between URLs. Letting in-flight checks finish means the report is accurate: nothing is counted as broken just because it was interrupted. Distinct exit codes let a CI job tell "links are broken" from "the job was cancelled". With paused time the test knows exactly how many checks finished in 250 ms: two rounds of two, plus the two in flight when the flag flipped.

## Checklist

- Ctrl+C sets a stop flag in a watch channel
- In-flight checks finish; unstarted URLs are reported as skipped
- Exit code 0, 1 or 2 as specified
- The stop logic is tested with paused time
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
