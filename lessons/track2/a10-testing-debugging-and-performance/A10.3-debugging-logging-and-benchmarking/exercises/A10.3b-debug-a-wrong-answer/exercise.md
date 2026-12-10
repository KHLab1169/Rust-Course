# Debug a wrong answer

This function should return the second largest value but returns the wrong result for [5, 5, 3]: fn second_largest(v: &[i32]) -> Option<i32> { let mut s = v.to_vec(); s.sort(); s.get(s.len() - 2).copied() }. Use dbg! or a debugger to find why, then fix it and add tests, including an empty slice.

## Hints

- dbg!(&s) after sorting shows [3, 5, 5].
- The second-to-last element is still the largest value when it is duplicated.
- Also note s.len() - 2 underflows for slices shorter than two: use checked_sub or dedup.

## Explanation

The original had two bugs, duplicates and an overflow that panics in debug builds for short inputs. A good bug report always adds the regression tests that would have caught both.

## Checklist

- This function should return the second largest value but returns the wrong result for [5, 5, 3]: fn second_largest(v: &[i32]) -> Option<i32> { let mut s = v.to_vec(); s.sort(); s.get(s.len() - 2).copied() }
- Use dbg! or a debugger to find why
- Fix it and add tests, including an empty slice
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
