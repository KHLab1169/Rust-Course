# A generic average

Write fn average<I>(items I) -> Option<f64> for any IntoIterator whose items convert into f64, returning None for an empty input. Call it with a Vec<u32>, an array of f32 and an iterator chain.

## Hints

- Bounds: I: IntoIterator, I::Item: Into<f64>.
- Keep a running sum and count in one pass.
- u32 implements Into<f64>; u64 does not, because it could lose precision.

## Explanation

The standard library only implements Into<f64> for conversions that cannot lose precision, so the compiler stops average(vec![u64]) instead of silently rounding. Use as f64 explicitly when you accept that risk.

## Checklist

- Write fn average<I>(items I) -> Option<f64> for any IntoIterator whose items convert into f64, returning None for an empty input
- Call it with a Vec<u32>, an array of f32 and an iterator chain
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
