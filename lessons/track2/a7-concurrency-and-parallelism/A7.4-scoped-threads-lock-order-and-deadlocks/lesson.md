# Scoped threads, lock order and deadlocks

Borrow local data from threads with thread::scope, split CPU work into chunks and merge per-thread results (map-reduce), avoid deadlock with a global lock order, and choose between channels, locks and atomics.

## Idea

`std::thread::spawn` needs a `'static` closure, because the new thread might outlive the function that started it. That is why the earlier lessons wrapped everything in `Arc`. **`std::thread::scope`** (stable since Rust 1.63) lifts the restriction: inside `thread::scope(|s| { ... })` you start threads with `s.spawn`, and Rust guarantees every one of them is joined before `scope` returns. The threads can therefore **borrow** local data, such as a slice, a `&Mutex` or a `&HashMap`, with no `Arc` and no cloning.

The usual way to split CPU work is **map-reduce**: cut the input into one chunk per thread with `chunks(size)`, let each thread compute a result for its chunk on its own data (a sum, or its own `HashMap` of counts), and merge the partial results at the end. Nothing is shared while the threads run, so nothing is locked. A shared `Mutex<HashMap>` gives the same answer but makes the threads queue for the lock, often slower than one thread. Collect the `JoinHandle`s into a `Vec` before joining: a lazy iterator that spawns and joins in one `map` runs the threads one after another.

When a thread must hold **two locks at once**, deadlock becomes possible: thread 1 holds A and waits for B while thread 2 holds B and waits for A, and neither ever continues. The standard cure is a **global lock order**: give every lock a rank (an account id, an address, an index) and always take the lower one first. Then no cycle of waiting threads can form. Other options are one lock around both, `try_lock` with a back-off, or redesigning so a single thread owns the data and others send it messages. Choose the tool by the job: **channels** to hand work or results between threads, **atomics** for a single counter or flag, **locks** for a small shared structure, and per-thread data plus a merge for bulk computation.

## How

- `thread::scope(|s| { s.spawn(|| ...); })`: threads may borrow locals; all are joined at the end of the scope.
- Split with `data.chunks(len.div_ceil(threads).max(1))`; `chunks(0)` panics.
- Collect `Vec<JoinHandle>` first, then join, or the threads run one by one.
- Map-reduce: per-thread results (a sum, a `HashMap`), merged after the join.
- Two locks: always lock the lower-ranked one first; never lock the same `Mutex` twice in one thread.

## Common mistakes

**Joining inside the same iterator that spawns.** `(0..4).map(|_| s.spawn(..)).map(|h| h.join())` runs the threads one at a time; collect the handles first.

**`chunks(len / threads)` with fewer items than threads.** The size becomes 0 and `chunks` panics; use `div_ceil` and `max(1)`.

**Taking two locks in whatever order the arguments came in.** Opposite transfers then deadlock; lock in a fixed order.

**Locking the same `Mutex` twice in one thread.** `std::sync::Mutex` is not re-entrant: the second `lock()` waits forever (check `from == to` first).

## Key points

- `thread::scope` lets threads borrow, because they are all joined before it returns.
- Per-thread results merged at the end beat a shared lock for bulk work.
- A single global lock order makes deadlock impossible.
- Channels for hand-offs, atomics for one value, locks for small shared state.
