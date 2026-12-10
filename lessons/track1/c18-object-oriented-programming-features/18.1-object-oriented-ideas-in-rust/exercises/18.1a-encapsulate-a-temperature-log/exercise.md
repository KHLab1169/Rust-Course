# Encapsulate a temperature log

Write a TempLog that keeps readings private and also caches the minimum and maximum, updated on every add. Expose add, min, max and len only.

## Hints

- Store readings Vec<f64>, min: Option<f64> and max: Option<f64>.
- In add, update min and max with f64::min and f64::max.
- min() and max() return Option<f64> so an empty log is handled.

## Explanation

map_or handles the first reading neatly, when there is no previous minimum. Since nothing outside can push to readings directly, the cache is always right.

## Checklist

- Write a TempLog that keeps readings private and also caches the minimum and maximum, updated on every add
- Expose add, min, max and len only
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
