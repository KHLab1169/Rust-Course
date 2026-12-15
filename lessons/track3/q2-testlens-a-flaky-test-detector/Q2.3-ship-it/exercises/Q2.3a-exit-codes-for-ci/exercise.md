# Exit codes for CI

Implement exit_code, the gate's decision: 0 when all is well, 1 for flaky tests that aren't allowed (only if fail_on_flaky is set), and 3 when any test is broken. 2 stays reserved for bad input or usage. Test each case.

Specification:
- Class { Stable, Flaky, Broken } and TestStats { id, class } are written for you.
- pub fn exit_code(stats: &[TestStats], allow: &HashSet<String>, fail_on_flaky: bool) -> u8 returns:
- 3 if any test is Broken, whatever the other arguments.
- Otherwise 1 if fail_on_flaky is true and some Flaky test's id isn't in allow.
- Otherwise 0.

Examples:
- One Stable test gives 0. One Flaky test with an empty allow-list gives 1, or 0 when fail_on_flaky is false.

Edge cases: a Flaky test in the allow-list gives 0. A Broken test gives 3 even when every flaky test is allowed. No tests at all gives 0.

## Hints

- Broken tests take priority, so check them first.
- Filter flaky tests by !allow.contains(&t.id).
- Keep this pure, so main only maps it to ExitCode.

## Explanation

A pure decision function makes the gate's policy obvious and fully testable. Distinct codes let a pipeline treat "new flakiness" as a warning stage and "broken" as a hard failure.
