# Examples for A2.3

## Worked example: Sorted data, ranges and a priority queue

BTreeMap keeps keys sorted, so iteration is ordered and range queries are cheap, at a small cost compared to HashMap. BinaryHeap always pops the largest item; wrap items in Reverse to pop the smallest instead.

## Example 1: Sorted data, ranges and a priority queue

The BTreeMap iterated in date order regardless of insertion order, and `range` returned just the days requested. The BinaryHeap popped the highest priority first, breaking the tie between the two 9s by name (tuples compare field by field). Wrapping in `Reverse` turned it into a min-heap for an efficient top-3.

## Example 2: Dijkstra's shortest paths with a min-heap

The min-heap always expands the closest unsettled city, so each city's first appearance is its shortest distance; later, longer entries are skipped. Toronto is reached directly at 540 km rather than via Ottawa (650) or Kingston (660). Using BTreeMap makes the output order deterministic.
