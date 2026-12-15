# A generic average

Write a generic average for any IntoIterator whose items convert into f64, returning None for an empty input. Call it with a Vec<u32>, an array of f32 and an iterator chain.

Specification:
- fn average<I>(items: I) -> Option<f64> where I: IntoIterator and I::Item: Into<f64>.
- It returns Some(the mean of the items), or None when there are no items.
- Go through the items once, keeping a running sum and count.

Examples:
- average(vec![1u32, 2, 3, 4]) is Some(2.5), average([2.5f32, 3.5]) is Some(3.0), and average((1..=10u8).filter(|n| n % 2 == 0)) is Some(6.0).

Edge cases: average(Vec::<u32>::new()) is None. A single item is its own average.

## Hints

- Bounds: I: IntoIterator, I::Item: Into<f64>.
- Keep a running sum and count in one pass, for example with fold((0.0, 0usize), ...).
- u32 implements Into<f64>; u64 does not, because it could lose precision.

## Explanation

The standard library only implements Into<f64> for conversions that cannot lose precision, so the compiler stops average(vec![u64]) instead of silently rounding. Use as f64 explicitly when you accept that risk.
