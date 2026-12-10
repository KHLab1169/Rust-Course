# Recap: Iterators and closures

## Summary

- Closures are anonymous functions that can capture variables; types are usually inferred.
- They implement Fn, FnMut or FnOnce depending on whether they read, change or move out what they capture.
- move gives a closure ownership of its captures, needed when it outlives the current scope.
- Iterators produce values with next; adaptors such as map and filter are lazy until consumed.
- Implement Iterator (type Item and next) to get every adaptor for free.
- Iterator chains compile to code as fast as hand-written loops.

## Functions

| Call | What it does |
| --- | --- |
| \|x\| x + 1 | A closure. |
| move \|\| ... | A closure that owns what it captures. |
| impl Fn(i32) -> i32 | Accept or return a closure. |
| .iter() / .iter_mut() / .into_iter() | Borrow, mutably borrow or consume items. |
| .map(f) / .filter(p) / .enumerate() / .zip(other) | Common adaptors. |
| .collect::<Vec<_>>() / .sum() / .count() | Consume an iterator. |
| .find(p) / .max_by_key(f) / .take(n) | Search, pick the largest, limit. |

## Next

Chapter 14 looks at Cargo in more depth, release profiles, publishing, documentation and workspaces.
