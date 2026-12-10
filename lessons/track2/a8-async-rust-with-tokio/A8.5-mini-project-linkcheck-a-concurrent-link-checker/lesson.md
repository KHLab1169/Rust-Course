# Mini-project: linkcheck, a concurrent link checker

Build a CLI that checks many URLs concurrently with a cap on requests in flight, a timeout per request, a polite rate limit per host and a clean Ctrl+C shutdown, with the network behind a trait so the tests use a fake and Tokio's paused clock.

## Idea

This mini-project puts the module together in a tool you can run in CI or on your own sites: **linkcheck** reads a list of URLs (or the links in a page), checks them concurrently, and reports which are broken. It needs everything from A08: tasks in a `JoinSet`, a `Semaphore` to cap requests in flight, timeouts so one dead server cannot stall the run, a per-host rate limit so you are polite to other people's servers, and a clean shutdown on Ctrl+C that still prints what it found.

The design that makes it testable is the same as in the Track 3 load tester: the network sits behind a small **trait**. `check_all` only knows that something can check a URL and return a `Status`; the app passes a `reqwest` client, the tests pass a fake that sleeps for a chosen time and records how many checks ran at once. With `#[tokio::test(start_paused = true)]` Tokio's clock is virtual, so a test that "waits" ten seconds for a timeout finishes instantly and the same way every run.

Shutdown is a **cooperative** affair in async Rust: a task cannot be stopped from outside in the middle of a step, but it can be told to stop. A `watch` channel (or `tokio_util`'s `CancellationToken`) carries a single "stop" flag that every worker checks before starting its next URL, and `tokio::signal::ctrl_c()` flips it. Checks already in flight finish, the rest are reported as skipped, and the exit code tells a CI job what happened: 0 all good, 1 broken links, 2 interrupted.

## How

- Core: `async fn check_all<C: Checker>(checker: Arc<C>, urls, opts) -> Vec<(String, Status)>`.
- Limit in flight with `Semaphore::acquire_owned()` held for the whole check.
- Bound each check with `tokio::time::timeout(d, fut)`; `Err(_)` means it timed out.
- Test with a fake `Checker` and `#[tokio::test(start_paused = true)]`.
- Stop with a `watch::channel(false)` flipped by `tokio::signal::ctrl_c()`; report skipped URLs.

## Common mistakes

**Letting the permit go too early.** `let _ = sem.acquire().await` drops the permit at once, and a permit dropped before the check ends frees its place while the request is still running; either way more checks run than the limit allows. Bind it to a name (`let _permit = ...`) and keep it alive for the whole check. Where to acquire is a choice, not a mistake: inside the task (as here) spawns every task at once and lets the permits decide how many run, while acquiring before `spawn` and moving the permit in, as Tokio's own documentation does for incoming requests, also caps how many tasks exist at all, which matters for very long lists.

**No timeout per request.** One server that never answers keeps the whole run open.

**Testing against real websites.** Tests become slow and flaky; put the network behind a trait and use a fake with paused time.

**Aborting tasks on Ctrl+C and printing nothing.** Let in-flight checks finish, report the rest as skipped and set the exit code.

## Key points

- Network behind a trait; fakes plus paused time make async tests fast and exact.
- Semaphore caps requests in flight; a token bucket per host caps the rate.
- Every request gets a timeout.
- Shutdown is cooperative: a watch flag, finished work reported, a meaningful exit code.
