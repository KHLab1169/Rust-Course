# Statistics

Write median(v) and mode(v) for a list of numbers, returning None for an empty list.

Specification:
- median(v: &mut [i32]) -> Option<f64> sorts v and returns the middle value; with an even count, the average of the two middle values.
- mode(v: &[i32]) -> Option<i32> returns the value that appears most often. If several tie, return the smallest of them.
- Both return None for an empty list.

Examples:
- For [3, 7, 1, 7, 2], median is Some(3.0) and mode is Some(7)
- For [4, 1, 3, 2], median is Some(2.5)

Edge cases: mode(&[5, 1, 5, 1]) is Some(1), the smaller of the two; one value is its own median and mode.

## Hints

- v.sort() sorts in place; that's why median takes &mut.
- With mid = v.len() / 2, an odd count's middle is v[mid]; an even count's are v[mid - 1] and v[mid].
- For mode, sort a copy (v.to_vec()), then walk runs of equal values and keep the longest. Only replace the best when a run is strictly longer, so ties keep the smaller value.

## Explanation

Converting to f64 before dividing keeps the .5 of an even median: (2 + 3) / 2 in integers is 2. Sorting puts equal values side by side, so counting runs finds the mode without a HashMap; lesson 8.3 shows the HashMap way.
