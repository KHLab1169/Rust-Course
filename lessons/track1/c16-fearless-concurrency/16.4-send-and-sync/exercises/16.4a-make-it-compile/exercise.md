# Make it compile

The starter's add_in_threads doesn't compile: it shares an Rc<RefCell<i32>> between threads. Switch to the thread-safe types so two threads can each add to the shared total.

Specification:
- fn add_in_threads(start: i32) -> i32 keeps a shared total that begins at start.
- Two threads add 5 and 7 to it; add_in_threads waits for both and returns the total.
- Use Arc and Mutex instead of Rc and RefCell.

Examples:
- add_in_threads(0) returns 12, and add_in_threads(5) returns 17.

Edge cases: a negative start works too: add_in_threads(-12) returns 0.

## Hints

- Replace Rc with Arc, and RefCell with Mutex.
- borrow_mut() becomes lock().unwrap(), and borrow() too.
- Clone the Arc once per thread, as the starter does with the Rc.

## Explanation

Arc gives shared ownership across threads (Send and Sync), and Mutex makes changing the value safe. The compiler error disappears because every type involved now carries the right marker traits.
