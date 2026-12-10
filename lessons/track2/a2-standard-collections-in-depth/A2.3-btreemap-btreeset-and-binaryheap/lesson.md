# BTreeMap, BTreeSet and BinaryHeap

Ordered maps and sets for sorted iteration and range queries, BinaryHeap as a priority queue, Reverse for a min-heap, and Ord for your own types.

## Idea

The **B-tree** collections keep keys **sorted**. `BTreeMap<K, V>` and `BTreeSet<T>` have O(log n) operations (instead of a hash map's average O(1)), and in return iteration is always in key order, and **range queries** are efficient: `map.range("b".."d")` or `set.range(10..=20)` visit only the keys in that interval. `first_key_value`/`last_key_value` give the minimum and maximum. Keys need `Ord` rather than `Hash`. Choose BTree collections when you need ordered output, ranges, or deterministic iteration (reports, tests, serialised output).

**`BinaryHeap<T>`** is a priority queue: `push` adds in O(log n) and `pop` always removes the **largest** element (it is a max-heap). For a min-heap, wrap values in **`std::cmp::Reverse`**: `heap.push(Reverse(cost))`. Tuples order field by field, so `(priority, name)` or `Reverse((distance, node))` give natural multi-key priorities.

Priority queues power schedulers, "top k" queries, merging sorted streams and graph algorithms. **Dijkstra's shortest-path algorithm** is the classic: a min-heap of `(distance, node)` always expands the closest unvisited node next.

## How

- `BTreeMap`/`BTreeSet`: sorted iteration, `range(a..b)`, `first_key_value`, `last_key_value`; keys need `Ord`.
- Use them for ordered or deterministic output and range queries.
- `BinaryHeap`: max-heap; `push`, `pop`, `peek`, `into_sorted_vec`.
- Min-heap: `Reverse(x)`; tuples order lexicographically.
- Top-k: keep a min-heap of size k.

## Common mistakes

**HashMap when output order matters.** Use BTreeMap or sort.

**Expecting BinaryHeap to pop the smallest.** It's a max-heap; use `Reverse`.

**Sorting a whole list to get the top k.** A size-k heap is cheaper for large inputs.

## Key points

- BTreeMap/BTreeSet keep keys sorted, with efficient range queries.
- They give deterministic iteration, at O(log n) per operation.
- BinaryHeap is a max-heap priority queue; `Reverse` makes a min-heap.
- Heaps power schedulers, top-k and Dijkstra.
