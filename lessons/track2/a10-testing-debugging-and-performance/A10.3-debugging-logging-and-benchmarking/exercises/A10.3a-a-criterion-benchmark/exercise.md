# A criterion benchmark

Benchmark two implementations of counting vowels (a loop with match and a filter with contains) using criterion, and report which is faster on a 10 KB string.

Write the two functions here first, so you know they agree. Then benchmark them in your own project.

Specification:
- fn by_match(s: &str) -> usize counts the letters a, e, i, o and u with match or matches!.
- fn by_contains(s: &str) -> usize gives the same answer by asking whether "aeiou" contains each character.
- The text is in lower case, so capital letters don't matter.

Examples:
- Both give 5 for "the quick brown fox".

Edge cases: an empty text gives 0. Accented letters such as é don't count.

## Hints

- matches!(b, b'a' | b'e' | b'i' | b'o' | b'u') gives true or false for one byte.
- In your project, add criterion = "0.5" under [dev-dependencies] and a [[bench]] section with harness = false.
- Put the benchmark in benches/vowels.rs using criterion_group! and criterion_main!.
- Wrap inputs in std::hint::black_box.

## Explanation

Criterion runs each function many times, warms up, detects outliers and reports confidence intervals, much like a proper load-test report rather than a single stopwatch reading. Byte matching wins here because it skips UTF-8 decoding.

## Checklist

- In your project, criterion benchmarks both functions on a 10 KB string
- You noted which is faster, and by how much
- You could explain each point out loud to someone else
