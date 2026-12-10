# Vec, stacks and queues

Vec capacity and growth, using Vec as a stack, VecDeque as a double-ended queue, and why LinkedList is rarely the right choice in Rust.

## Idea

`Vec<T>` is the default collection, and knowing how it grows helps you use it well. A vector has a **length** (elements in use) and a **capacity** (allocated space). When a push exceeds the capacity, it allocates a bigger buffer (roughly doubling) and moves the elements, so `push` is **amortised O(1)**. If you know the final size, `Vec::with_capacity(n)` or `reserve(n)` avoids the repeated reallocations; `shrink_to_fit` releases unused space.

A `Vec` is a perfect **stack** (`push`/`pop`/`last`), and `insert(0, x)` or `remove(0)` are O(n) because everything shifts. For a **queue**, use **`VecDeque<T>`**, a ring buffer with O(1) `push_back`, `push_front`, `pop_front` and `pop_back`; it is the right tool for breadth-first search, job queues and sliding windows. Other useful methods: `retain` (filter in place), `dedup` (remove consecutive duplicates), `drain(range)` (remove and iterate), `swap_remove` (O(1) removal that doesn't keep order), `sort_unstable` (faster when stability doesn't matter), `binary_search` on sorted data, and `chunks`/`windows`.

**`LinkedList`** exists but is rarely the right choice: each node is a separate allocation, cache behaviour is poor, and VecDeque does most of its jobs faster.

## How

- `with_capacity(n)` / `reserve(n)` when the size is known; `len()` vs `capacity()`.
- Stack: `push`, `pop`, `last`; avoid `insert(0)` and `remove(0)` on large vectors.
- Queue/deque: `VecDeque` with `push_back`, `pop_front`, etc.
- In-place tools: `retain`, `dedup`, `drain`, `swap_remove`, `sort_unstable`, `binary_search`.
- `chunks(n)`, `windows(n)` for grouped and sliding views.

## Common mistakes

**`remove(0)` in a loop.** Quadratic time. Use VecDeque.

**Pushing thousands of items without `with_capacity` when the size is known.** Extra reallocations.

**`binary_search` on unsorted data.** Results are meaningless. Sort first.

## Key points

- Vec grows by reallocating; push is amortised O(1); reserve when size is known.
- Vec is a stack; VecDeque is the queue/deque.
- `retain`, `dedup`, `drain`, `windows`, `chunks` work in place or as views.
- LinkedList is rarely the right choice.
