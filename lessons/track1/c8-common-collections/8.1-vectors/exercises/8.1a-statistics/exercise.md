# Statistics

Write median(v: &mut [i32]) -> Option<f64> and mode(v: &[i32]) -> Option<i32>. Return None for an empty input.

## Hints

- Sort the vector with v.sort() first; the middle element (or the average of the two middle ones) is the median.
- For the mode, sort a copy (v.to_vec()) so equal values sit together, then measure each run of equal values and keep the longest.
- Return early with if v.is_empty() { return None; }

## Explanation

Sorting a copy makes the median easy and puts equal values next to each other, so the mode is the longest run. The best run is replaced only by a strictly longer one, so a tie returns the smallest value. Taking &mut [i32] rather than &mut Vec<i32> accepts any mutable slice (lesson 4.4).

## Checklist

- Write median(v: &mut [i32]) -> Option<f64> and mode(v: &[i32]) -> Option<i32>
- Return None for an empty input
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
