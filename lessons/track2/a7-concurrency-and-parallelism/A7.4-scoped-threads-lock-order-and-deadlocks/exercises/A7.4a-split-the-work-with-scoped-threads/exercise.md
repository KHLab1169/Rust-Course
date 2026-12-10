# Split the work with scoped threads

std::thread::scope lets threads borrow data from the function that starts them, because every thread is joined before scope returns. No Arc and no cloning.

Specification:
- parallel_sum(data, threads) adds up data using up to `threads` threads, each summing one contiguous chunk. threads = 0 counts as 1, and more threads than items is fine.
- word_counts(docs, threads) counts words across all documents, splitting the documents between up to `threads` threads. A word is a whitespace-separated piece, lowercased, with leading and trailing ASCII punctuation removed; pieces that become empty are skipped. Each thread builds its own HashMap; merge them at the end.

Examples:
- parallel_sum(&[1, 2, 3, 4, 5], 2) returns 15
- word_counts(&["Hello, world!", "hello again"], 2) gives hello: 2, world: 1, again: 1

Use thread::scope in both functions.

## Hints

- Work out a chunk size first: len.div_ceil(threads.max(1)).max(1). chunks(size) then gives at most `threads` chunks, and never a size of 0 (chunks(0) panics).
- Inside thread::scope(|s| ...), spawn one s.spawn(move || ...) per chunk; each closure borrows its chunk. Collect the handles into a Vec first, then join them all: joining inside the same map would run the threads one by one.
- For words: piece.trim_matches(|c: char| c.is_ascii_punctuation()).to_lowercase(). Merge the per-thread maps with *total.entry(word).or_insert(0) += n.

## Explanation

Scoped threads, stable since Rust 1.63, remove the usual 'static requirement: the compiler knows every thread ends before thread::scope returns, so borrowing a slice is safe. Giving each thread its own HashMap and merging at the end (map-reduce) avoids a shared Mutex, which would make the threads take turns. Collecting the JoinHandles before joining matters: a lazy iterator that spawns and joins in one map runs each thread to completion before starting the next, giving a correct answer with no parallelism at all. rayon's par_chunks and fold/reduce do the same split and merge for you.
