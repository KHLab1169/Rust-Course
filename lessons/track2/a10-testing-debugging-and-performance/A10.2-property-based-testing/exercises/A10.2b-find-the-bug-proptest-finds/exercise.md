# Find the bug proptest finds

This parser has a bug: fn parse_csv_line(s: &str) -> Vec<String> { s.split(',').map(|x| x.trim().to_string()).collect() } paired with fn join(fields: &[String]) -> String { fields.join(",") }. Write a round-trip property, let proptest find a failing input, and explain the bug.

## Hints

- Generate vectors of strings with prop::collection::vec(".*", 1..5).
- Fields containing commas or leading spaces break the round trip.
- The fix in the test is to restrict inputs, or better, to quote fields properly in join.

## Explanation

Proptest shrinks the failure to something tiny like a single comma, which immediately explains the bug. In production you would use the csv crate, which quotes fields correctly.

## Checklist

- This parser has a bug: fn parse_csv_line(s: &str) -> Vec<String> { s.split(',').map(|x| x.trim().to_string()).collect() } paired with fn join(fields: &[String]) -> String { fields.join(",") }
- Write a round-trip property, let proptest find a failing input, and explain the bug
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
