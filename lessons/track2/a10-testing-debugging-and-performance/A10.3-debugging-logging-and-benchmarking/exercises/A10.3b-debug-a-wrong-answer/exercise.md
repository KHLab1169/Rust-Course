# Debug a wrong answer

The starter's second_largest returns the wrong result for [5, 5, 3], and panics for short slices. Use dbg! or a debugger to find why, then fix it and add tests, including an empty slice.

Specification:
- fn second_largest(v: &[i32]) -> Option<i32> returns the second largest different value in v, or None if there isn't one.
- Repeated values count once: in [5, 5, 3] the largest is 5 and the second largest is 3.
- It never panics, whatever the length of v.
- Add your own regression tests: they aren't graded.

Examples:
- second_largest(&[5, 5, 3]) is Some(3), and second_largest(&[1, 9, 4]) is Some(4).

Edge cases: second_largest(&[7]), second_largest(&[]) and second_largest(&[2, 2]) are all None.

## Hints

- dbg!(&s) after sorting shows [3, 5, 5].
- The second-to-last element is still the largest value when it is duplicated: dedup removes repeats from a sorted Vec.
- s.len() - 2 underflows for slices shorter than two: use checked_sub, which returns None instead.

## Explanation

The original had two bugs, duplicates and an overflow that panics in debug builds for short inputs. A good bug report always adds the regression tests that would have caught both.
