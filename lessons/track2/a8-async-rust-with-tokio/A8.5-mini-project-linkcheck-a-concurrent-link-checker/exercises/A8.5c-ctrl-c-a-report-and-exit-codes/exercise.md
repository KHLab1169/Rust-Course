# Ctrl+C, a report and exit codes

Stop cleanly on Ctrl+C: a watch channel carries a stop flag that workers check before starting each URL. Checks in flight finish, unstarted URLs are reported as skipped, and the process exits with 0 (all good), 1 (broken links) or 2 (interrupted). Test the stop logic with paused time.

Write one worker and the exit code here first, where the tests can stand in for the channel and the network. Then, in your own project, run several workers on a shared list of URLs.

Specification:
- enum Outcome is written for you.
- async fn work(urls: impl Iterator<Item = String>, stopped: impl Fn() -> bool, check: impl AsyncFn(&str) -> bool) -> Vec<Outcome> is one worker. Before each URL it calls stopped(). If that is false, it awaits check(&url) and reports Checked with the answer; if it is true, it reports Skipped without checking. It reports every URL, in order.
- fn exit_code(broken: usize, skipped: usize) -> i32 gives 2 if any URL was skipped, otherwise 1 if any was broken, otherwise 0.

Examples:
- With the URLs a, b and c, and a stop that comes while a is being checked, a is Checked, and b and c are Skipped.

Edge cases: a check that is already running when the stop comes still counts as checked. With both broken and skipped URLs, the exit code is 2.

## Hints

- Ask stopped() once for each URL, before the check starts.
- In your project: let (tx, rx) = watch::channel(false); spawn a task that awaits tokio::signal::ctrl_c() and then sends true. stopped becomes || *rx.borrow().
- Several workers can share the URLs through a Mutex around the iterator.
- Test with paused time: start the run, sleep 250 ms of virtual time, send true, and count Checked versus Skipped.

## Explanation

The watch channel holds only the latest value, which is exactly what a stop flag needs, and borrow() is a cheap check between URLs. Letting in-flight checks finish means the report is accurate: nothing is counted as broken just because it was interrupted. Distinct exit codes let a CI job tell "links are broken" from "the job was cancelled". With paused time the test knows exactly how many checks finished in 250 ms: two rounds of two, plus the two in flight when the flag flipped.

## Checklist

- In your project, Ctrl+C sets a stop flag in a watch channel
- In-flight checks finish; unstarted URLs are reported as skipped
- The process exits with code 0, 1 or 2 as specified
- The stop logic is tested with paused time
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
