# Weekly temperatures

Store seven daily temperatures in an array of f64, then print the highest, the lowest and the average.

## Hints

- let temps = [21.5, 19.0, ...]; with seven values.
- Start max at f64::MIN and min at f64::MAX, then loop with for t in temps.
- The average is the sum divided by temps.len() as f64.

## Explanation

as f64 converts the usize length so it can divide a float; Rust never converts number types silently. Later you will write the same thing with temps.iter().cloned().fold(f64::MIN, f64::max), but a plain loop is clear and fast.

## Checklist

- Store seven daily temperatures in an array of f64
- Print the highest, the lowest and the average
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
