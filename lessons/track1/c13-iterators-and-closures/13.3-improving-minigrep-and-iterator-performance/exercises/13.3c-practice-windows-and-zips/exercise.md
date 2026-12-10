# Practice: Windows and zips

Write increases(values) and pairwise_diffs(a, b) using iterator adaptors.

Specification:
- increases counts how many times a value is larger than the one before it, using windows(2).
- pairwise_diffs returns, for two slices, the differences b[i] - a[i] for each position, stopping at the shorter one, using zip.
- Neither function uses indexing like values[i].

Examples:
- increases(&[1, 3, 2, 4, 5]) returns 3
- pairwise_diffs(&[1, 2, 3], &[4, 4]) returns [3, 2]

Edge cases: increases on 0 or 1 values is 0; equal neighbours don't count.

## Hints

- windows(2) gives overlapping pairs: [1, 3], [3, 2], ...
- zip stops at the end of the shorter slice.
- count() counts what's left after filter.

## Explanation

windows and zip replace index arithmetic, so there are no off-by-one mistakes and no bounds checks. They compile to the same tight loop you'd write by hand, which is the book's point about zero-cost iterators.
