# Remove the duplicates

Write dedup_keep_order(v) that removes repeated values but keeps the first time each value appears, in the original order.

Specification:
- v is a &[i32]; return a new Vec<i32>.

Examples:
- dedup_keep_order(&[3, 1, 3, 2, 1]) returns vec![3, 1, 2]

Edge cases: an empty slice gives an empty Vec; repeats don't have to be next to each other: [1, 2, 1] gives [1, 2].

## Hints

- Keep a HashSet of the values you've seen, and a Vec for the answer.
- seen.insert(x) returns true only the first time x goes in: that's exactly when to push it.
- Sorting first and calling dedup() also removes repeats, but loses the original order.

## Explanation

A HashSet answers "have I seen this?" in one step however long the list is, while out.contains(&x) would scan the answer every time. Vec::dedup only removes repeats that sit next to each other, which is why it needs sorting first.
