# Practice: Shared state with Arc and Mutex

Write an Inventory that many threads can update at once, and a function that proves it.

Specification:
- Inventory wraps Arc<Mutex<HashMap<String, i64>>> and derives Clone (cloning shares the same map).
- add(&self, item, qty) adds qty (which may be negative) to the item's count.
- count(&self, item) returns the current count (0 if unknown).
- stress(threads, adds_per_thread) creates an Inventory, starts threads that each call add("widget", 1) that many times, joins them all and returns the final count.

Examples:
- stress(8, 1000) returns 8000

Edge cases: clones of an Inventory see each other's changes.

## Hints

- lock().unwrap() gives a guard that lets you change the map; the lock is released when the guard is dropped.
- Clone the Inventory (which clones the Arc) for each thread.
- Join every handle before reading the final count.

## Explanation

Arc shares ownership across threads and Mutex makes sure only one thread changes the map at a time. Dropping the handles instead of joining them reads the count while threads are still running: the kind of bug that passes sometimes, which is why the test asks for an exact total.
