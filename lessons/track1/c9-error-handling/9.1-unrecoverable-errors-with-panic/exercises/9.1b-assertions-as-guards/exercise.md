# Assertions as guards

Write percentage(part, whole) that panics with a clear message when whole is 0, instead of returning a meaningless number.

Specification:
- part and whole are u32 values; return part as a percentage of whole, as an f64.
- When whole is 0, panic with exactly the message "whole must not be zero".
- main is written for you: it calls it once with good values and once with 0, so you can read the panic message and its location.

Examples:
- percentage(3, 8) returns 37.5
- percentage(1, 0) panics with "whole must not be zero"

Edge cases: percentage(0, 5) is 0.0, and percentage(5, 5) is 100.0.

## Hints

- Check whole == 0 first, with panic!("whole must not be zero") inside the if.
- Convert before dividing: part as f64 / whole as f64, then multiply by 100.0.
- With integers, 3 / 8 is 0, so the answer would always be 0 or 100.

## Explanation

A panic is right here because dividing by zero means the caller has a bug: the function's contract says whole is never 0. The message and the file and line in the panic output tell whoever reads it what went wrong and where. For input from users, a Result is better, as lesson 9.2 shows.
