# Practice: Operators and newtypes

Overload operators for length types, and use the newtype pattern to implement Display for a Vec.

Specification:
- Millimeters(u32) and Meters(u32) derive Debug, PartialEq, Clone and Copy.
- impl Add for Millimeters (adds them) and impl Add<Meters> for Millimeters (converts the meters: 1 m = 1000 mm).
- Wrapper(Vec<String>) implements Display as the items joined with ", " inside square brackets.

Examples:
- Millimeters(500) + Meters(2) is Millimeters(2500)
- Wrapper(vec!["a", "b"]) displays as "[a, b]"

Edge cases: an empty Wrapper displays as "[]".

## Hints

- Add<Meters> means "the right-hand side is Meters"; the default is Self.
- Output is the type the + expression produces.
- write!(f, ...) writes formatted text into the formatter.

## Explanation

Newtypes make units part of the type, so adding meters to millimeters converts correctly instead of silently mixing them. The orphan rule forbids implementing Display for Vec<String> directly (neither is yours); wrapping it in your own type is the standard way round it.
