# Weekly temperatures

Write summary(temps) that takes seven daily temperatures and returns the highest, the lowest and the average.

Specification:
- temps is an array of seven f64 values; return a tuple (highest, lowest, average).
- Use a loop: there's no built-in for this yet.
- main is written for you: it prints the summary of one week.

Examples:
- summary([21.5, 19.0, 23.1, 18.4, 25.0, 22.2, 20.7]) returns (25.0, 18.4, about 21.414)

Edge cases: a week below freezing works too: the highest of [-5.0, -3.0, -8.0, -1.0, -4.0, -6.0, -2.0] is -1.0.

## Hints

- Start highest at f64::MIN and lowest at f64::MAX, then loop with for t in temps.
- In the loop, compare t with each and keep the better one, and add t to a running sum.
- The average is the sum divided by temps.len() as f64.

## Explanation

Starting highest at 0.0 looks natural but is a bug: in a cold week nothing beats 0.0, so it would be reported as the highest. f64::MIN and f64::MAX are the safe starting points, because any real value replaces them. as f64 converts the usize length so it can divide a float; Rust never converts number types silently.
