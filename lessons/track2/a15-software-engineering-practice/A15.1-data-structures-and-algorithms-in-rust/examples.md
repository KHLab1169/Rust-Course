# Examples for A15.1

## Worked example: The standard collections and what each is good at

Choosing a collection is choosing costs. Vec is the default: contiguous memory makes it fast even when Big-O says otherwise. VecDeque when you remove from the front, HashMap for lookups by key, BTreeMap when you need the keys in order or a range, BinaryHeap when you only ever want the largest. binary_search returns Ok(index) when found and Err(where it would go) when not.

## Example 1: An accidental O(n²) and its O(n) fix

Both versions find the same 5,000 duplicates, but `Vec::contains` checks every item each time, so the first loop does roughly n²/2 comparisons while the HashSet version does n hash lookups. `HashSet::insert` returns false when the value was already there, which makes the duplicate count a one-liner.

## Example 2: BTreeMap ranges and a bounded heap for top-k

`range(1005..1031)` walks only the matching keys because a BTreeMap is ordered. Wrapping values in `Reverse` turns the max-heap into a min-heap, so popping whenever it holds more than k removes the smallest and leaves the k largest. `partition_point` is binary search for the first item where a condition becomes false.
