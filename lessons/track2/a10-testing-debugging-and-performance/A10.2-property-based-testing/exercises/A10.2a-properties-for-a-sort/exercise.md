# Properties for a sort

Write my_sort(v: &mut [i32]) using insertion sort and test three properties with proptest: the output is ordered, it has the same length, and it matches the standard sort (an oracle).

Write the function here first. Then, in your own project, write the property tests.

Specification:
- fn my_sort(v: &mut [i32]) sorts v from small to large, in place, with your own insertion sort. It doesn't call the standard sort.

Examples:
- [5, -2, 9, 5, 0] becomes [-2, 0, 5, 5, 9].

Edge cases: an empty list and a list with one number stay as they are. Equal numbers are all kept.

## Hints

- Insertion sort: for each position, swap the number to the left while the one before it is larger.
- In your project, generate inputs with prop::collection::vec(any::<i32>(), 0..100).
- Ordered means every window of two satisfies w[0] <= w[1].
- For the oracle, clone the input, call sort(), and compare.

## Explanation

Comparing against a trusted implementation (the oracle) is one of the strongest properties you can write. Property tests complement example tests rather than replace them.

## Checklist

- In your project, proptest checks three properties: the output is ordered, it has the same length, and it matches the standard sort (an oracle)
- Breaking my_sort on purpose makes proptest fail with a small input
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
