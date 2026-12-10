# Flaky tests in Rust

Recognise the usual causes of flaky Rust tests (shared files and environment variables between parallel tests, real time and sleeps, unseeded randomness, HashMap order, fixed ports) and fix each with isolation, injection and waiting on conditions; detect flakiness by rerunning tests many times.

## Idea

A **flaky test** passes and fails with the same code. It's worse than a missing test, because people learn to rerun and ignore red builds. Rust removes many causes (no data races in safe code), but `cargo test` runs tests **in parallel threads of one process**, which creates its own: two tests writing the same file, one test's `std::env::set_var` changing another's environment, or two tests binding the same port.

The other usual causes are the same as in any language: **real time** (a sleep that's long enough on a laptop and too short on a loaded CI machine, a date check around midnight), **randomness** without a fixed seed, **ordering** (iterating a `HashMap`, whose order changes between runs, then comparing with a list), and **external services** that are slow or down.

The fixes follow one principle: make the test control everything it depends on. Give each test its own temporary directory, pass configuration in instead of reading the environment, inject clocks and random generators, sort before comparing, and **wait for a condition** with a timeout instead of sleeping. To detect flakiness, rerun: `cargo nextest run --retries 2` reports tests that only passed on a retry.

## How

- Isolate: `tempfile::tempdir()` per test; bind to port 0 and read the chosen port back.
- Inject: pass config maps, clocks and seeded RNGs as parameters.
- Order: compare sorted Vecs or use BTreeMap when order matters.
- Wait: poll a condition with a timeout instead of `thread::sleep`.
- Detect: rerun loops, `cargo nextest run --retries N`, `-- --test-threads=1` as an experiment.

## Common mistakes

**Fixing flakiness with `--test-threads=1` in CI.** It hides shared state and slows every run.

**Adding retries and moving on.** Retries are a detector, not a fix; track and remove the cause.

**Longer sleeps.** They make the suite slower and only move the failure to a busier machine.

**Comparing HashMap iteration order.** Sort first, or use BTreeMap.

## Key points

- Parallel tests in one process share files, environment variables and ports.
- Time, randomness, ordering and external services are the other usual causes.
- Isolate and inject; wait on conditions; sort before comparing.
- Rerun to detect, then fix the cause.
