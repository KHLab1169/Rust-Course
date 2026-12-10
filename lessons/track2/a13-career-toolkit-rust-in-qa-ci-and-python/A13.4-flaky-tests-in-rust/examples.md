# Examples for A13.4

## Worked example: A rerun detector for one flaky test

Running the same test many times with no code change is the simplest flakiness detector: a test that sometimes passes and sometimes fails is flaky by definition. In a real project, cargo nextest run --retries 2 reports tests that only passed on a retry, and a loop like for i in $(seq 50); do cargo test name || break; done reproduces a flake locally.

## Example 1: HashMap order versus a stable comparison

Rust deliberately randomises `HashMap` iteration order between runs to resist denial-of-service attacks, so a test that compares keys in their iteration order can pass for a week and then fail. Sorting, or collecting into a `BTreeMap`, makes the comparison deterministic.

## Example 2: Port 0 instead of a fixed port

The test then passes the real address (from `local_addr`) to the client it's testing. The same idea, "let each test get its own resource", applies to temporary directories, database schemas and environment configuration.
