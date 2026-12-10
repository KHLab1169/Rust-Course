# An LRU cache

Complete LruCache, the bounded cache behind most in-memory caching: when it is full, the least recently used entry is dropped.

Specification:
- LruCache::new(capacity) panics with a message containing "capacity" when capacity is 0.
- put(key, value) stores or replaces the value and counts as a use. If the cache then holds more than capacity entries, the least recently used one is removed.
- get(&key) returns Some(&value) and counts as a use, or None.
- hits and misses count the get calls that found or did not find a value; hit_rate() is hits / (hits + misses), or 0.0 before any lookup.
- len() and is_empty() report the number of entries.

Example: with capacity 2, after put a, put b, get a, put c, the cache holds a and c: b was used least recently.

A HashMap for the values plus a VecDeque of keys in order of use is enough here; production caches (the lru crate, moka) use a linked list for O(1) updates.

## Hints

- Keep the keys in a VecDeque in order of use: on every get that finds the key and every put, remove the key from wherever it is and push it to the back.
- After inserting, if the map is over capacity, pop the front key of the deque and remove it from the map.
- hit_rate needs a guard for zero lookups; convert the counters with as f64.

## Explanation

An LRU cache bets that what was used recently will be used again, which is true of most web traffic. The map gives O(1) lookups; the deque here makes each use O(n), which is fine for a small cache and is why real implementations pair the map with a doubly linked list. The hit rate is the number to watch in production: a cache that rarely hits adds memory and complexity for nothing.
