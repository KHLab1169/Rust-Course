# Encapsulate a temperature log

Write a TempLog that keeps its readings private and caches the minimum and maximum, updating them on every add. Expose new, add, min, max, len and is_empty only.

Specification:
- The fields readings: Vec<f64>, min: Option<f64> and max: Option<f64> are written for you, and stay private.
- TempLog::new() makes an empty log.
- add(&mut self, t: f64) records a reading and updates the cached min and max.
- min() and max() return the lowest and highest reading so far, or None for an empty log; len() returns the number of readings, and is_empty() whether there are none.
- #[derive(Default)] on the struct is written for you: clippy expects a public type with new() to have a Default too.

Examples:
- After adding 21.0, -4.5 and 30.2, len() is 3, min() is Some(-4.5) and max() is Some(30.2).

Edge cases: an empty log has no min or max. After a single reading, min and max are both that reading, even if it's negative.

## Hints

- In add, push the reading, then update min and max.
- self.min.map_or(t, |m| m.min(t)) is t for the first reading, and the smaller of the two after that.
- min() and max() just return the cached fields.

## Explanation

map_or handles the first reading neatly, when there is no previous minimum. Since nothing outside can push to readings directly, the cache is always right.
