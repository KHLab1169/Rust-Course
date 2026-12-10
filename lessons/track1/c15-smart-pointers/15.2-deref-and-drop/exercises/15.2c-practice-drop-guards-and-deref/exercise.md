# Practice: Drop guards and Deref

Write a guard that records when it's dropped, and a wrapper that derefs to str.

Specification:
- Guard::new(name, log) takes a name and a log borrowed as &mut Vec<String>, pushes "start NAME" into the log, and returns the guard.
- When a Guard is dropped, it pushes "end NAME".
- Name(String) implements Deref with Target = str, so every str method works on a Name.

Examples:
- a guard a created inside a block gives the log start a, end a once the block ends
- Name("Ferris".into()).len() is 6

Edge cases: drop(guard) ends it early.

## Hints

- Push "start NAME" in new, before building the Guard. The guard keeps the &mut borrow of the log, so nothing else can touch the log while the guard is alive.
- Drop::drop runs automatically when the value goes out of scope, or when you pass it to drop(guard).
- deref returns &self.0, which turns &String into &str.

## Explanation

Drop guards are how Rust does cleanup (unlocking a Mutex, closing a file, finishing a timer) without any code at the call site. Deref makes a wrapper feel like what it wraps, so a Name can be used wherever a &str is expected.
