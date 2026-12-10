# Ship it

Add a clap CLI with a --min-runs filter and --json output, an exit code that fails CI when new flaky tests appear, a GitHub Action example, and documentation.

## Idea

testlens earns its place when it runs automatically. In CI, it becomes a **quality gate**: after the test step, download the last N reports, run testlens, and **fail the pipeline** when a new flaky test appears. That requires deliberate **exit codes** (0 clean, 1 new flaky or regressed tests, 2 bad input or usage) and an **allow-list** file of known flaky tests being worked on, so the gate catches new problems without blocking every build on old ones. Each allow-list entry should name an owner or ticket, so it doesn't become a graveyard.

The CLI follows the usual pattern: a directory or glob of reports, `--min-runs` to require enough data, `--json` for dashboards and bots, and `--fail-on-flaky` to enable the gate. The human report should lead with what to act on: the number of flaky and regressed tests, then a table sorted by impact (lowest pass rate, most runs), then the slowest tests.

Document the tool like a product: what problem it solves, a one-command quick start, the classification rules in plain words, the exit codes, and a GitHub Action snippet. That README is often the first thing a hiring manager reads.

## How

- Exit codes: 0 clean, 1 actionable findings, 2 usage or input errors.
- Allow-list file for known flaky tests, with owners or tickets.
- `--min-runs`, `--json`, `--fail-on-flaky` flags.
- Report: summary line, impact-sorted table, slowest tests.
- README: problem, quick start, rules, exit codes, CI snippet.

## Common mistakes

**A gate that fails on every known flake.** Teams disable it. Use an allow-list with owners.

**Exit code 1 for both findings and crashes.** Distinguish actionable findings from input errors.

**Reports that bury the action.** Lead with counts and the worst offenders.

## Key points

- Exit codes turn the analyser into a CI quality gate.
- Allow-lists separate new problems from known, owned ones.
- Human reports lead with actions; JSON feeds other tools.
- Document rules and exit codes clearly.
