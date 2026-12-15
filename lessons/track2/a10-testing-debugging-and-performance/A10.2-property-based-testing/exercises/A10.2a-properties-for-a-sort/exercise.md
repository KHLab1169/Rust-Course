# Properties for a sort

Write my_sort(v: &mut Vec<i32>) using insertion sort and test three properties with proptest: the output is ordered, it has the same length, and it matches the standard sort (an oracle).

## Hints

- Generate inputs with prop::collection::vec(any::<i32>(), 0..100).
- Ordered means every window of two satisfies w[0] <= w[1].
- For the oracle, clone the input, call sort(), and compare.

## Explanation

Comparing against a trusted implementation (the oracle) is one of the strongest properties you can write. Property tests complement example tests rather than replace them.

## Checklist

- Write my_sort(v: &mut Vec<i32>) using insertion sort and test three properties with proptest: the output is ordered, it has the same length, and it matches the standard sort (an oracle)
- my_sort doesn't call the standard sort; only the test does
- Breaking my_sort on purpose makes proptest fail with a small input
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
