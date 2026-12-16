# Find the bug proptest finds

The function parse_csv_line has a bug when it is paired with join: some fields don't come back as they were. Write a round-trip property, let proptest find a failing input, and explain the bug.

Write the property as an ordinary function here first. Then, in your own project, give it to proptest.

Specification:
- parse_csv_line and join are written for you. Leave them as they are.
- fn round_trips(fields: &[String]) -> bool is the property: true if joining the fields and parsing the line gives exactly the same fields back.
- fn counterexample() -> Vec<String> returns fields that do not survive the round trip. Let proptest find them, or work them out yourself.

Examples:
- round_trips is true for the fields "a" and "b2".

## Hints

- The property joins first and parses second, then compares with the fields it started from.
- Which characters mean something special to parse_csv_line?
- In your project, generate vectors of strings with prop::collection::vec(".*", 1..5).
- The fix in the test is to restrict inputs, or better, to quote fields properly in join.

## Explanation

Proptest shrinks the failure to something tiny like a single comma, which immediately explains the bug. In production you would use the csv crate, which quotes fields correctly.

## Checklist

- In your project, proptest runs the property on any text and finds a failing input
- You can name the smallest failing input and say which function is wrong
- cargo build shows no warnings
- cargo clippy has nothing to report
