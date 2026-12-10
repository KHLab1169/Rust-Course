# Examples for 16.4

## Worked example: The compiler refusing Rc across threads

Send means ownership of a value can move to another thread; Sync means a shared reference can be used from several threads. Types made only of Send and Sync parts get the traits automatically. Rc's counter is not atomic, so the compiler stops it at the thread boundary; swap in Arc and it compiles.

## Example 1: The compiler refusing Rc across threads

The error says that `Rc<Vec<i32>>` cannot be sent between threads safely, because it does not implement `Send`, and points at the closure capturing it. The same program with `Arc` instead of `Rc` compiles and runs: the type system encodes which types are thread-safe, so the data race never gets a chance to happen.

## Example 2: Checking Send and Sync with generic functions

Generic functions with `Send` or `Sync` bounds act as compile-time checks: the program compiles only if each type satisfies them. `Settings` got both traits automatically because its fields have them; RefCell is Send but not Sync, and Rc is neither, which is why those lines are commented out. Wrapped in `Arc<Mutex<_>>`, Settings is shared and modified across threads.
