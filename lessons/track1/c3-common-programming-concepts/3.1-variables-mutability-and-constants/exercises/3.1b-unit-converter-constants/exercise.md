# Unit converter constants

Define constants for centimetres per inch (2.54) and metres per mile (1609.344). Print how many centimetres are in 12 inches and how many metres are in 26.2 miles.

## Hints

- Constants need a type: const CM_PER_INCH: f64 = 2.54;
- Constant names are written in SCREAMING_SNAKE_CASE.
- Multiply with * and print with {:.1} for one decimal place.

## Explanation

{:.1} formats a float with one decimal place. Writing 12 instead of 12.0 would make inches an integer, and Rust will not multiply an integer by an f64 without an explicit conversion.

## Checklist

- Define constants for centimetres per inch (2.54) and metres per mile (1609.344)
- Print how many centimetres are in 12 inches and how many metres are in 26.2 miles
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
