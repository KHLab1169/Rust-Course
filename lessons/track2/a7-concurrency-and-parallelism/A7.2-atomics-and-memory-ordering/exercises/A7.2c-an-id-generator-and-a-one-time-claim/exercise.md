# An ID generator and a one-time claim

Two building blocks made from atomics, with no Mutex.

Specification:
- IdGen::new(start) makes a generator; next(&self) returns start, then start + 1, and so on. It takes &self, so one IdGen can be shared by many threads, and no two calls ever return the same id.
- Prize::new() (and Default) is unclaimed. claim(&self, id) gives the prize to id if nobody has it yet and returns Ok(()); otherwise it returns Err(winner) with the id that already holds it. Ids start at 1; 0 means unclaimed.
- winner() returns Some(id) once claimed, None before.

Examples:
- IdGen::new(100): next() is 100, then 101
- claim(3) is Ok(()); then claim(5) is Err(3) and winner() is Some(3)

Use fetch_add for the generator and compare_exchange for the claim: a load followed by a store leaves a gap where another thread can slip in.

## Hints

- IdGen::new stores start in an AtomicU64; next is self.next.fetch_add(1, Ordering::Relaxed), which returns the old value.
- claim: self.winner.compare_exchange(0, id, ...) returns Ok(0) if it wrote id, or Err(current) if someone was already there.
- Turn Result<u32, u32> into Result<(), u32> with .map(|_| ()). winner() loads the value and maps 0 to None.

## Explanation

fetch_add and compare_exchange use the processor's own atomic instructions (one instruction on x86 and on newer ARM chips, a short retry loop on older ARM), so they are both atomic and fast: no thread ever waits for a lock. Relaxed is enough for the generator because only uniqueness matters, not the order other memory is seen in. For the claim, Release on success and Acquire on load make sure that anything the winner wrote before claiming is visible to whoever reads winner() afterwards. A load followed by a store would pass a single-threaded test and still fail in production, which is why the race test uses a Barrier to start sixteen threads at once.
