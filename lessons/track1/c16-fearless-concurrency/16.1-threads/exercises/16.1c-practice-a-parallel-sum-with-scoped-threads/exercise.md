# Practice: A parallel sum with scoped threads

Write parallel_sum(values, parts) that splits the work across threads with std::thread::scope.

Specification:
- Split values into parts chunks of roughly equal size (use chunks with a size rounded up), sum each chunk on its own thread, and add the results.
- parts is at least 1; if it's larger than the number of values, that's fine.
- Use thread::scope so the threads can borrow values without Arc.

Examples:
- parallel_sum(&(1..=100).collect::<Vec<i64>>(), 4) returns 5050

Edge cases: an empty slice returns 0; parts = 1 still works.

## Hints

- div_ceil rounds the chunk size up, so there are never more than parts chunks.
- Inside thread::scope(|s| ...), s.spawn can borrow from values.
- Collect the handles first, then join them all; joining inside the same map would run the threads one by one.

## Explanation

Scoped threads are guaranteed to finish before scope returns, which is why they may borrow local data. Collecting the handles before joining matters: a lazy map that spawns and joins in one step runs everything sequentially.
