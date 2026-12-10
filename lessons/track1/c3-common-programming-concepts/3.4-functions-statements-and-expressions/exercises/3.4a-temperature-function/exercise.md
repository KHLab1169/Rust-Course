# Temperature function

Write celsius_to_fahrenheit(c: f64) -> f64 and print a small table for 0, 25, 37 and 100 degrees.

## Hints

- The formula is c * 9.0 / 5.0 + 32.0.
- The function body can be a single expression without a semicolon.
- Loop over an array of the four values in main.

## Explanation

{c:>5.1} right-aligns in five characters with one decimal place, so the table lines up. Writing 9 / 5 with integers would give 1, which is why every literal here has a decimal point.

## Checklist

- Write celsius_to_fahrenheit(c: f64) -> f64 and print a small table for 0, 25, 37 and 100 degrees
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
