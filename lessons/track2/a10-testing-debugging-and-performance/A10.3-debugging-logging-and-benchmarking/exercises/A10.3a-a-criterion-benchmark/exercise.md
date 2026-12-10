# A criterion benchmark

Benchmark two implementations of counting vowels (a loop with match and a filter with contains) using criterion, and report which is faster on a 10 KB string.

## Hints

- Add criterion = "0.5" under [dev-dependencies] and a [[bench]] section with harness = false.
- Put the benchmark in benches/vowels.rs using criterion_group! and criterion_main!.
- Wrap inputs in std::hint::black_box.

## Explanation

Criterion runs each function many times, warms up, detects outliers and reports confidence intervals, much like a proper load-test report rather than a single stopwatch reading. Byte matching wins here because it skips UTF-8 decoding.

## Checklist

- Benchmark two implementations of counting vowels (a loop with match and a filter with contains) using criterion, and report which is faster on a 10 KB string
- You could explain each point out loud to someone else
