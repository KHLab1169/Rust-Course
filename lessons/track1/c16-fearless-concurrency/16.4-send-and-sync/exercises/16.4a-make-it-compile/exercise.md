# Make it compile

Fix the example by switching to the thread-safe types, then extend it so two threads each add to a shared total stored inside.

## Hints

- Replace Rc with Arc.
- To change the number, wrap it as Arc<Mutex<i32>>.
- Clone the Arc once per thread.

## Explanation

Arc gives shared ownership across threads (Send and Sync), and Mutex makes changing the value safe. The compiler error disappears because every type involved now carries the right marker traits.

## Checklist

- Fix the example by switching to the thread-safe types
- Extend it so two threads each add to a shared total stored inside
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
