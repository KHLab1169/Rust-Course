# Data structures and algorithms in Rust

Pick the right standard collection by its cost (Vec, VecDeque, HashMap, BTreeMap, BinaryHeap), read code in Big-O terms, and write merging, binary search and top-k yourself once.

## Idea

Every program is built from a handful of data structures, and choosing between them is choosing costs. **Big-O notation** describes how the work grows with the input: O(1) stays flat, O(log n) grows by one step each time the data doubles, O(n) doubles with it, and O(n²) quadruples. The most common performance bug in real code is a hidden O(n) inside a loop, such as `vec.contains(&x)` checked for every item, which quietly makes the whole loop O(n²).

Rust's standard collections each make a different trade. **Vec** is the default: contiguous memory, O(1) push and index, and the fastest iteration of anything. **VecDeque** adds O(1) at the front, so it is the queue. **HashMap** and **HashSet** give O(1) average lookups by key, in no order. **BTreeMap** and **BTreeSet** keep keys sorted with O(log n) operations, so ordered iteration and `range` queries are cheap. **BinaryHeap** always hands back the largest item in O(log n), which makes it the priority queue and the tool for "top k".

Algorithms come with the slice type: `sort` (stable) and `sort_unstable` are O(n log n), `binary_search` and `partition_point` are O(log n) on sorted data, `dedup` removes neighbouring duplicates and `select_nth_unstable` finds the k-th element in O(n) without a full sort. Writing merge, binary search and a bounded heap yourself once, as in this lesson's exercise, is how you learn their edge cases; in production code you call the standard versions, which are tuned and tested.

## How

- Default to `Vec`; switch only for a reason you can name.
- Membership tests in a loop: build a `HashSet` once instead of calling `contains` on a Vec.
- Ordered keys or ranges: `BTreeMap`. Largest first: `BinaryHeap` (use `Reverse` for smallest first).
- Sort once, then `binary_search` many times.
- Top k of n: a heap of size k is O(n log k); `select_nth_unstable` is O(n).

## Common mistakes

**`contains` on a Vec inside a loop.** Build a HashSet once.

**Reaching for LinkedList or BTreeMap by habit.** Vec is faster for most workloads.

**Sorting everything to get the top few.** Use a bounded heap or `select_nth_unstable`.

**`binary_search` on unsorted data.** It returns a wrong answer, not an error.

## Key points

- Big-O predicts growth: O(1), O(log n), O(n), O(n log n), O(n²).
- Vec by default; VecDeque, HashMap, BTreeMap and BinaryHeap each for a named reason.
- Sorted data unlocks binary search and ranges.
- A heap of size k finds the top k in one pass.
