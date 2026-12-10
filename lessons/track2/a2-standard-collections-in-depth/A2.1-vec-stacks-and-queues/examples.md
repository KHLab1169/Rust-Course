# Examples for A2.1

## Worked example: Capacity, stacks and a queue

A Vec doubles its capacity when it runs out, so pushes are cheap on average; with_capacity avoids reallocations when you know the size. VecDeque is a ring buffer with O(1) pushes and pops at both ends. LinkedList exists, but cache-friendly Vec and VecDeque beat it for almost every workload.

## Example 1: Capacity, stacks, queues and in-place tools

Capacity grew in jumps (4, 8, 16, 32), so 20 pushes needed only four reallocations. The Vec served as an undo stack, and VecDeque served as a queue with a priority job pushed to the front. `retain` and `dedup` cleaned the data in place; `binary_search` returns `Ok(index)` when found and `Err(insertion_point)` when not.

## Example 2: Why queues shouldn't use Vec::remove(0)

Removing from the front of a Vec shifts all remaining elements, so draining it is O(n²), while VecDeque's ring buffer pops from the front in O(1). Exact times vary, so only the comparison is printed; the gap grows with the size of the queue.
