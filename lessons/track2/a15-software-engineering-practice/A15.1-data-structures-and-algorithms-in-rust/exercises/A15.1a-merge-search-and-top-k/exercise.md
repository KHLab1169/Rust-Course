# Merge, search and top-k

Three classic building blocks, written with slices and the standard collections.

Specification:
- merge_sorted(a, b) takes two sorted slices and returns one sorted Vec with every item of both, in a single pass (no sort call).
- first_index(items, target) takes a sorted slice and returns Some(index) of the first item equal to target, or None. Halve the range each step: about 20 looks for a million items.
- top_k(items, k) returns the k largest values, largest first. Keep a BinaryHeap of at most k items (wrap values in Reverse to make it a min-heap) instead of sorting everything. Fewer than k items returns them all; k = 0 returns an empty Vec.

Examples:
- merge_sorted(&[1, 4, 9], &[2, 4]) returns [1, 2, 4, 4, 9]
- first_index(&[1, 2, 2, 2, 3], 2) returns Some(1)
- top_k(&[5, 1, 9, 3, 7], 2) returns [9, 7]

Edge cases: empty slices; duplicates in top_k are kept.

## Hints

- merge_sorted: walk both slices with two indexes, pushing the smaller front item; then extend with whatever is left of either side.
- first_index: keep lo = 0 and hi = items.len(); if items[mid] < target move lo to mid + 1, otherwise hi = mid. At the end check items[lo].
- top_k: push Reverse(x) and pop whenever the heap holds more than k; the heap then drops the smallest each time.

## Explanation

Merging is the linear step inside merge sort and inside every database merge join. The binary search form that moves hi down on equality lands on the first match, like slice::partition_point and binary_search_by in the standard library. A bounded heap finds the top k in O(n log k) time and O(k) memory, which matters when n is millions of log lines and k is ten. In production code reach for sort_unstable, binary_search and select_nth_unstable first; writing them once is how you learn their cost and edge cases.
