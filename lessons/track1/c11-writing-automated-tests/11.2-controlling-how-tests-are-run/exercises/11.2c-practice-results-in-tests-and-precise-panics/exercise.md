# Practice: Results in tests and precise panics

Write parse_port(text) and clamp_volume(v), then make sure your own tests cover them (the grader adds its own).

Specification:
- parse_port(text: &str) -> Result<u16, String> accepts a whole number from 1 to 65535, with spaces around it allowed. Errors: "not a number: TEXT" (TEXT trimmed) or "port out of range: N" for 0 or more than 65535.
- clamp_volume(v: i32) -> u8 returns v limited to 0..=100, but panics with "volume must not be negative" if v is below 0, because a negative volume means a bug in the caller.

Examples:
- parse_port(" 8080 ") returns Ok(8080)
- parse_port("99999") returns Err("port out of range: 99999")
- clamp_volume(150) returns 100

Tip: tests can return Result<(), String> so you can use ? inside them.

## Hints

- Parse into a wider type such as u64 so 99999 gives your range error instead of a parse error.
- assert!(v >= 0, "...") panics with that message.
- v.min(100) as u8 is safe once v is between 0 and 100.

## Explanation

Parsing into u16 directly would report 99999 as "not a number", a misleading message; parsing wider and checking the range keeps the two errors distinct. Tests that return Result can use ?, and #[should_panic(expected = ...)] makes sure it panics for the right reason.
