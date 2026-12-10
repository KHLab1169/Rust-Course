# Parameters that destructure

Write fn distance(&(x1, y1): &(f64, f64), &(x2, y2): &(f64, f64)) -> f64 using patterns in the parameters, and use it in a for loop over pairs of points.

## Hints

- The pattern goes where the parameter name usually is.
- The formula is ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt().
- Loop with for w in points.windows(2) and call distance(&w[0], &w[1]).

## Explanation

windows(2) yields overlapping pairs of neighbours, perfect for routes and time series. The pattern in the parameter saves a line of let destructuring in the body.

## Checklist

- Write fn distance(&(x1, y1): &(f64, f64), &(x2, y2): &(f64, f64)) -> f64 using patterns in the parameters, and use it in a for loop over pairs of points
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
