# Threads

Start threads with thread::spawn, wait for them with join, move data into a thread with a move closure, and borrow local data safely with scoped threads.

## Idea

A **thread** runs code concurrently with the rest of the program. `thread::spawn(|| { ... })` starts one with a closure and returns a **`JoinHandle`**; calling **`handle.join()`** waits for the thread to finish and returns its result (or an error if it panicked). When `main` returns, the process ends and any threads still running are stopped, so join the threads whose work you need. The order in which threads run is up to the operating system and differs between runs.

A spawned thread may outlive the function that created it, so its closure cannot borrow local variables. Rust requires a **`move` closure** that takes ownership of what it uses: `thread::spawn(move || { println!("{v:?}"); })`. The compiler explains this if you forget, because a borrow could otherwise dangle.

When threads only need to borrow data for a bounded time, **`thread::scope`** is simpler: threads spawned inside a scope are guaranteed to finish before the scope ends, so they **can** borrow local variables, even mutably for distinct parts. Rust's ownership and borrowing rules apply across threads, which is why the compiler catches data races before the program runs: the "fearless concurrency" of the chapter's title.

## How

- `let h = thread::spawn(move || work());` then `h.join().unwrap()` for the result.
- Unjoined threads stop when main returns.
- `move` closures transfer ownership into the thread.
- `thread::scope(|s| { s.spawn(|| ...); })` lets threads borrow locals.
- Thread order is not deterministic; don't rely on it.

## Common mistakes

**Forgetting to join.** Threads are stopped when main returns, possibly mid-work.

**Relying on thread execution order.** It varies between runs.

**Fighting `move` when you only need short borrows.** Use `thread::scope`.

## Key points

- `thread::spawn` starts a thread; `join` waits and returns its result.
- Spawned closures must `move` what they use.
- `thread::scope` allows borrowing locals safely.
- Ownership rules apply across threads, preventing data races at compile time.
