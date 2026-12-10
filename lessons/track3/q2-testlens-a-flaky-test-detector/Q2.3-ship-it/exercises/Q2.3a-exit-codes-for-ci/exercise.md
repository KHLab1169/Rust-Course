# Exit codes for CI

Implement fn exit_code(stats: &[TestStats], allow: &HashSet<String>, fail_on_flaky: bool) -> u8 returning 0 when all is well, 1 when there are flaky tests not in the allow-list (only if fail_on_flaky), and 3 when any test is broken (2 stays reserved for bad input or usage). Test each case.

## Hints

- Broken tests take priority, so check them first.
- Filter flaky tests by !allow.contains(&t.id).
- Keep this pure, so main only maps it to ExitCode.

## Explanation

A pure decision function makes the gate's policy obvious and fully testable. Distinct codes let a pipeline treat "new flakiness" as a warning stage and "broken" as a hard failure.

## Checklist

- Implement fn exit_code(stats: &[TestStats], allow: &HashSet<String>, fail_on_flaky: bool) -> u8 returning 0 when all is well, 1 when there are flaky tests not in the allow-list (only if fail_on_flaky), and 3 when any test is broken (2 stays reserved for bad input or usage)
- Test each case
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
