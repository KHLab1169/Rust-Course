# Recap: Standard collections in depth

## Summary

- Vec is the default list and stack; with_capacity avoids reallocations.
- VecDeque is a ring buffer queue with O(1) work at both ends.
- HashMap and HashSet need Hash and Eq keys; tuples and derived structs work.
- BTreeMap and BTreeSet keep keys sorted and support range queries.
- BinaryHeap is a max-heap priority queue; Reverse turns it into a min-heap.

## Functions

| Call | What it does |
| --- | --- |
| Vec::with_capacity(n) | Preallocate room. |
| VecDeque::push_back / pop_front | Queue operations. |
| #[derive(Hash, PartialEq, Eq)] | Make a type usable as a hash key. |
| a.intersection(&b) / a.union(&b) | Set algebra. |
| btree.range(a..b) | Iterate keys in a range, in order. |
| BinaryHeap::push / pop / peek | Priority queue operations. |
| std::cmp::Reverse(x) | Invert ordering, for min-heaps. |

## Next

A03 goes deeper into ownership, the stack and heap, and lifetimes.
