"""Autograded exercises for modules A07 (Concurrency and parallelism) and A08 (Async Rust with Tokio).

The grader compiles one file with rustc and no outside crates, so these use the standard library only:
threads, atomics, channels and locks for A07, and std's Future, Waker and Wake for A08, which is how
Tokio works underneath.
"""

from ..rspec import ASYNC_PRELUDE, ex

# ---------------------------------------------------------------- A7.2 atomics
ex(
    "A7.2",
    "An ID generator and a one-time claim",
    "Two building blocks made from atomics, with no Mutex.\n\n"
    "Specification:\n"
    "- IdGen::new(start) makes a generator; next(&self) returns start, then start + 1, and so on. It takes &self, so one IdGen can be shared by many threads, and no two calls ever return the same id.\n"
    "- Prize::new() (and Default) is unclaimed. claim(&self, id) gives the prize to id if nobody has it yet and returns Ok(()); otherwise it returns Err(winner) with the id that already holds it. Ids start at 1; 0 means unclaimed.\n"
    "- winner() returns Some(id) once claimed, None before.\n\n"
    "Examples:\n- IdGen::new(100): next() is 100, then 101\n- claim(3) is Ok(()); then claim(5) is Err(3) and winner() is Some(3)\n\n"
    "Use fetch_add for the generator and compare_exchange for the claim: a load followed by a store leaves a gap where another thread can slip in.",
    r"""use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct IdGen {
    next: AtomicU64,
}

impl IdGen {
    pub fn new(start: u64) -> Self {
        todo!()
    }

    pub fn next(&self) -> u64 {
        todo!()
    }
}

#[derive(Default)]
pub struct Prize {
    winner: AtomicU32,
}

impl Prize {
    pub fn new() -> Self {
        todo!()
    }

    pub fn claim(&self, id: u32) -> Result<(), u32> {
        todo!()
    }

    pub fn winner(&self) -> Option<u32> {
        todo!()
    }
}
""",
    r"""use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct IdGen {
    next: AtomicU64,
}

impl IdGen {
    pub fn new(start: u64) -> Self {
        IdGen {
            next: AtomicU64::new(start),
        }
    }

    pub fn next(&self) -> u64 {
        // One indivisible read-and-add: no other thread can get the same value.
        self.next.fetch_add(1, Ordering::Relaxed)
    }
}

#[derive(Default)]
pub struct Prize {
    winner: AtomicU32,
}

impl Prize {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn claim(&self, id: u32) -> Result<(), u32> {
        // Write id only if the value is still 0; either way we learn what was there.
        self.winner
            .compare_exchange(0, id, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
    }

    pub fn winner(&self) -> Option<u32> {
        match self.winner.load(Ordering::Acquire) {
            0 => None,
            id => Some(id),
        }
    }
}
""",
    [
        (
            "Ids count up from the start",
            'let ids = IdGen::new(100);\nassert_eq!(ids.next(), 100);\nassert_eq!(ids.next(), 101);\nassert_eq!(ids.next(), 102);\nassert_eq!(IdGen::new(0).next(), 0, "a generator starting at 0 hands out 0 first");',
        ),
        (
            "Eight threads never share an id",
            'let ids = IdGen::new(1);\nlet all: Vec<u64> = std::thread::scope(|s| {\n    let handles: Vec<_> = (0..8)\n        .map(|_| s.spawn(|| (0..1000).map(|_| ids.next()).collect::<Vec<u64>>()))\n        .collect();\n    handles.into_iter().flat_map(|h| h.join().unwrap()).collect()\n});\nlet unique: std::collections::HashSet<u64> = all.iter().copied().collect();\nassert_eq!(unique.len(), 8000, "8,000 ids taken, so 8,000 different ids");\nassert_eq!(unique.iter().max(), Some(&8000), "no id skipped");',
        ),
        (
            "The first claim wins",
            'let prize = Prize::new();\nassert_eq!(prize.winner(), None, "unclaimed at first");\nassert_eq!(prize.claim(3), Ok(()));\nassert_eq!(prize.winner(), Some(3));\nassert_eq!(prize.claim(5), Err(3), "later claims learn who won");\nassert_eq!(prize.claim(3), Err(3), "even the winner cannot claim twice");\nassert_eq!(prize.winner(), Some(3));',
        ),
        (
            "Exactly one winner in a race",
            'let prize = Prize::default();\nlet start = std::sync::Barrier::new(16);\nlet results: Vec<Result<(), u32>> = std::thread::scope(|s| {\n    let handles: Vec<_> = (1..=16)\n        .map(|id| {\n            let (prize, start) = (&prize, &start);\n            s.spawn(move || {\n                start.wait(); // every thread tries at the same moment\n                prize.claim(id)\n            })\n        })\n        .collect();\n    handles.into_iter().map(|h| h.join().unwrap()).collect()\n});\nassert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "exactly one thread wins");\nlet winner = prize.winner().expect("someone won");\nfor r in results.iter().filter(|r| r.is_err()) {\n    assert_eq!(*r, Err(winner), "every loser sees the same winner");\n}',
        ),
    ],
    [
        ("fetch_add(1, Ordering::Relaxed)", "fetch_add(2, Ordering::Relaxed)"),
        (
            "        self.winner\n            .compare_exchange(0, id, Ordering::AcqRel, Ordering::Acquire)\n            .map(|_| ())\n",
            "        self.winner.store(id, Ordering::Release);\n        Ok(())\n",
        ),
        (".map(|_| ())", ".map(|_| ()).map_err(|_| id)"),
        ("            0 => None,\n            id => Some(id),", "            id => Some(id),"),
    ],
    [
        "IdGen::new stores start in an AtomicU64; next is self.next.fetch_add(1, Ordering::Relaxed), which returns the old value.",
        "claim: self.winner.compare_exchange(0, id, ...) returns Ok(0) if it wrote id, or Err(current) if someone was already there.",
        "Turn Result<u32, u32> into Result<(), u32> with .map(|_| ()). winner() loads the value and maps 0 to None.",
    ],
    "fetch_add and compare_exchange are single hardware instructions on common CPUs, so they are both atomic and fast: no thread ever waits for a lock. Relaxed is enough for the generator because only uniqueness matters, not the order other memory is seen in. For the claim, Release on success and Acquire on load make sure that anything the winner wrote before claiming is visible to whoever reads winner() afterwards. A load followed by a store would pass a single-threaded test and still fail in production, which is why the race test uses a Barrier to start sixteen threads at once.",
    eid="A7.2c",
    label="",
)

# ---------------------------------------------------------------- A7.4 scoped threads
ex(
    "A7.4",
    "Split the work with scoped threads",
    "std::thread::scope lets threads borrow data from the function that starts them, because every thread is joined before scope returns. No Arc and no cloning.\n\n"
    "Specification:\n"
    "- parallel_sum(data, threads) adds up data using up to `threads` threads, each summing one contiguous chunk. threads = 0 counts as 1, and more threads than items is fine.\n"
    "- word_counts(docs, threads) counts words across all documents, splitting the documents between up to `threads` threads. A word is a whitespace-separated piece, lowercased, with leading and trailing ASCII punctuation removed; pieces that become empty are skipped. Each thread builds its own HashMap; merge them at the end.\n\n"
    'Examples:\n- parallel_sum(&[1, 2, 3, 4, 5], 2) returns 15\n- word_counts(&["Hello, world!", "hello again"], 2) gives hello: 2, world: 1, again: 1\n\n'
    "Use thread::scope in both functions.",
    r"""use std::collections::HashMap;
use std::thread;

pub fn parallel_sum(data: &[u64], threads: usize) -> u64 {
    todo!()
}

pub fn word_counts(docs: &[&str], threads: usize) -> HashMap<String, usize> {
    todo!()
}
""",
    r"""use std::collections::HashMap;
use std::thread;

/// How many items each thread gets, so that `threads` chunks cover all of `len` (never 0).
fn chunk_size(len: usize, threads: usize) -> usize {
    len.div_ceil(threads.max(1)).max(1)
}

pub fn parallel_sum(data: &[u64], threads: usize) -> u64 {
    let size = chunk_size(data.len(), threads);
    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn count_into(counts: &mut HashMap<String, usize>, doc: &str) {
    for piece in doc.split_whitespace() {
        let word = piece.trim_matches(|c: char| c.is_ascii_punctuation()).to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
}

pub fn word_counts(docs: &[&str], threads: usize) -> HashMap<String, usize> {
    let size = chunk_size(docs.len(), threads);
    let partials: Vec<HashMap<String, usize>> = thread::scope(|s| {
        let handles: Vec<_> = docs
            .chunks(size)
            .map(|chunk| {
                s.spawn(move || {
                    let mut counts = HashMap::new();
                    for doc in chunk {
                        count_into(&mut counts, doc);
                    }
                    counts
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut total = HashMap::new();
    for part in partials {
        for (word, n) in part {
            *total.entry(word).or_insert(0) += n;
        }
    }
    total
}
""",
    [
        (
            "Sums match a plain sum",
            'assert_eq!(parallel_sum(&[1, 2, 3, 4, 5], 2), 15);\nlet big: Vec<u64> = (1..=10_000).collect();\nfor t in [1, 2, 3, 4, 7, 16] {\n    assert_eq!(parallel_sum(&big, t), 50_005_000, "with {t} threads");\n}',
        ),
        (
            "Edge cases: no data, 0 threads, more threads than items",
            'assert_eq!(parallel_sum(&[], 4), 0, "an empty slice sums to 0");\nassert_eq!(parallel_sum(&[5, 6], 0), 11, "0 threads counts as 1");\nassert_eq!(parallel_sum(&[5, 6], 10), 11, "more threads than items");',
        ),
        (
            "Counting words across documents",
            'let docs = ["Hello, world!", "hello again", "World... HELLO?"];\nlet counts = word_counts(&docs, 2);\nassert_eq!(counts.get("hello"), Some(&3), "case is ignored");\nassert_eq!(counts.get("world"), Some(&2), "punctuation is trimmed");\nassert_eq!(counts.get("again"), Some(&1));\nassert_eq!(counts.len(), 3);',
        ),
        (
            "The thread count does not change the answer",
            'let docs: Vec<String> = (0..50).map(|i| format!("alpha beta{} gamma, alpha!", i % 5)).collect();\nlet refs: Vec<&str> = docs.iter().map(|s| s.as_str()).collect();\nlet one = word_counts(&refs, 1);\nassert_eq!(one.get("alpha"), Some(&100));\nassert_eq!(one.get("beta3"), Some(&10));\nfor t in [0, 2, 3, 8, 100] {\n    assert_eq!(word_counts(&refs, t), one, "with {t} threads");\n}\nassert!(word_counts(&[], 3).is_empty());\nassert!(word_counts(&["  ...  !!"], 2).is_empty(), "pieces that are only punctuation are skipped");',
        ),
        (
            "Both functions use thread::scope",
            'let src = include_str!("exercise.rs");\nlet mine = src.split("mod grader_tests").next().unwrap_or("");\nassert!(mine.matches("scope(").count() >= 2, "use std::thread::scope in parallel_sum and in word_counts");',
        ),
    ],
    [
        ("    len.div_ceil(threads.max(1)).max(1)\n", "    len / threads\n"),
        ("    len.div_ceil(threads.max(1)).max(1)\n", "    len.div_ceil(threads).max(1)\n"),
        (".to_lowercase();", ".to_string();"),
        ("            *total.entry(word).or_insert(0) += n;\n", "            total.insert(word, n);\n"),
        ("piece.trim_matches(|c: char| c.is_ascii_punctuation())", "piece"),
    ],
    [
        "Work out a chunk size first: len.div_ceil(threads.max(1)).max(1). chunks(size) then gives at most `threads` chunks, and never a size of 0 (chunks(0) panics).",
        "Inside thread::scope(|s| ...), spawn one s.spawn(move || ...) per chunk; each closure borrows its chunk. Collect the handles into a Vec first, then join them all: joining inside the same map would run the threads one by one.",
        "For words: piece.trim_matches(|c: char| c.is_ascii_punctuation()).to_lowercase(). Merge the per-thread maps with *total.entry(word).or_insert(0) += n.",
    ],
    "Scoped threads, stable since Rust 1.63, remove the usual 'static requirement: the compiler knows every thread ends before thread::scope returns, so borrowing a slice is safe. Giving each thread its own HashMap and merging at the end (map-reduce) avoids a shared Mutex, which would make the threads take turns. Collecting the JoinHandles before joining matters: a lazy iterator that spawns and joins in one map runs each thread to completion before starting the next, giving a correct answer with no parallelism at all. rayon's par_chunks and fold/reduce do the same split and merge for you.",
    eid="A7.4a",
    label="",
)

ex(
    "A7.4",
    "Bank transfers without deadlock",
    "Each account has its own Mutex, so transfers between different accounts can run at the same time. A transfer must hold both accounts' locks at once, and that is where deadlocks come from: thread 1 locks A then waits for B while thread 2 locks B then waits for A.\n\n"
    "Specification:\n"
    "- Bank::new(balances) makes one account per balance; account ids are indexes.\n"
    "- balance(id) returns Some(balance), or None for an unknown id. total() is the sum of all balances.\n"
    "- transfer(from, to, amount) moves amount from one account to the other and returns Ok(()). Errors, checked in this order: TransferError::SameAccount if from == to, NoSuchAccount if either id is unknown, InsufficientFunds if from holds less than amount (then nothing changes).\n"
    "- Always lock the account with the smaller id first, whichever direction the money goes. Two threads moving money back and forth between the same two accounts must never deadlock.\n\n"
    "Example: Bank::new(&[100, 50]); transfer(0, 1, 30) is Ok(()), then balances are 70 and 80.",
    r"""use std::sync::Mutex;

#[derive(Debug, PartialEq)]
pub enum TransferError {
    SameAccount,
    NoSuchAccount,
    InsufficientFunds,
}

pub struct Bank {
    accounts: Vec<Mutex<u64>>,
}

impl Bank {
    pub fn new(balances: &[u64]) -> Self {
        todo!()
    }

    pub fn balance(&self, id: usize) -> Option<u64> {
        todo!()
    }

    pub fn total(&self) -> u64 {
        todo!()
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        todo!()
    }
}
""",
    r"""use std::sync::Mutex;

#[derive(Debug, PartialEq)]
pub enum TransferError {
    SameAccount,
    NoSuchAccount,
    InsufficientFunds,
}

pub struct Bank {
    accounts: Vec<Mutex<u64>>,
}

impl Bank {
    pub fn new(balances: &[u64]) -> Self {
        Bank {
            accounts: balances.iter().map(|&b| Mutex::new(b)).collect(),
        }
    }

    pub fn balance(&self, id: usize) -> Option<u64> {
        self.accounts.get(id).map(|a| *a.lock().unwrap())
    }

    pub fn total(&self) -> u64 {
        self.accounts.iter().map(|a| *a.lock().unwrap()).sum()
    }

    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> Result<(), TransferError> {
        if from == to {
            return Err(TransferError::SameAccount); // locking one Mutex twice would deadlock
        }
        if from >= self.accounts.len() || to >= self.accounts.len() {
            return Err(TransferError::NoSuchAccount);
        }
        // Every thread takes the locks in the same global order (smaller id first),
        // so no two threads can each hold one lock while waiting for the other.
        let (low, high) = (from.min(to), from.max(to));
        let mut low_guard = self.accounts[low].lock().unwrap();
        let mut high_guard = self.accounts[high].lock().unwrap();
        let (src, dst) = if from == low {
            (&mut *low_guard, &mut *high_guard)
        } else {
            (&mut *high_guard, &mut *low_guard)
        };
        if *src < amount {
            return Err(TransferError::InsufficientFunds);
        }
        *src -= amount;
        *dst += amount;
        Ok(())
    }
}
""",
    [
        (
            "A simple transfer",
            'let bank = Bank::new(&[100, 50]);\nassert_eq!(bank.transfer(0, 1, 30), Ok(()));\nassert_eq!((bank.balance(0), bank.balance(1)), (Some(70), Some(80)));\nassert_eq!(bank.transfer(1, 0, 80), Ok(()), "the whole balance can be sent");\nassert_eq!((bank.balance(0), bank.balance(1)), (Some(150), Some(0)));\nassert_eq!(bank.total(), 150);',
        ),
        (
            "Errors change nothing",
            "let bank = Bank::new(&[10, 20]);\nassert_eq!(bank.transfer(0, 1, 11), Err(TransferError::InsufficientFunds));\nassert_eq!(bank.transfer(1, 1, 5), Err(TransferError::SameAccount));\nassert_eq!(bank.transfer(0, 7, 5), Err(TransferError::NoSuchAccount));\nassert_eq!(bank.transfer(9, 0, 5), Err(TransferError::NoSuchAccount));\nassert_eq!((bank.balance(0), bank.balance(1)), (Some(10), Some(20)));\nassert_eq!(bank.balance(2), None);",
        ),
        (
            "Opposite transfers at the same time finish",
            'let bank = Bank::new(&[1_000, 1_000, 1_000]);\nstd::thread::scope(|s| {\n    for (from, to) in [(0, 1), (1, 0), (1, 2), (2, 1), (2, 0), (0, 2)] {\n        let bank = &bank;\n        s.spawn(move || {\n            for _ in 0..20_000 {\n                let _ = bank.transfer(from, to, 3);\n            }\n        });\n    }\n});\nassert_eq!(bank.total(), 3_000, "money is never created or lost");',
        ),
        (
            "The smaller id is locked first",
            'let src = include_str!("exercise.rs");\nlet body = src.split("fn transfer").nth(1).unwrap_or("").split("mod grader_tests").next().unwrap_or("");\nassert!(body.contains("min(") || body.contains("< to") || body.contains("< from") || body.contains("> to") || body.contains("> from"), "pick the lock order by comparing the ids");',
        ),
    ],
    [
        ("        if *src < amount {", "        if *src <= amount {"),
        (
            "        if from >= self.accounts.len() || to >= self.accounts.len() {\n            return Err(TransferError::NoSuchAccount);\n        }\n",
            "",
        ),
        ("        *dst += amount;\n", ""),
        (
            "        if from == to {\n            return Err(TransferError::SameAccount); // locking one Mutex twice would deadlock\n        }\n",
            "",
        ),
    ],
    [
        "Check the errors before taking any lock: from == to first (locking the same Mutex twice deadlocks), then both ids against self.accounts.len().",
        "let (low, high) = (from.min(to), from.max(to)); lock low, then high.",
        "Then decide which guard is the source: if from == low it is the first guard, otherwise the second. Compare with amount before changing anything.",
    ],
    "Deadlock needs four things at once; the one that is easiest to remove is circular waiting, and a single global lock order removes it: if every thread takes locks in increasing id order, no cycle of waiting threads can form. Databases do the same with row locks, and the same rule applies to any code that takes two locks. Other options are a single lock around everything (simple but serialises all transfers), try_lock with back-off, or a message-passing design where one thread owns the accounts. The stress test starts six threads moving money in opposite directions; a version that locks `from` first usually hangs within a few hundred transfers.",
    eid="A7.4b",
    label="",
)

# ---------------------------------------------------------------- A8.3 rate limiting
ex(
    "A8.3",
    "A token-bucket rate limiter",
    "A Semaphore limits how many requests run at once; a token bucket limits how many start per second. Real clients use both. This one takes the current time as an argument, so it can be tested without waiting.\n\n"
    "Specification:\n"
    "- TokenBucket::new(capacity, refill_per_sec) starts full, with its clock at Duration::ZERO.\n"
    "- try_acquire(now) first adds refill_per_sec tokens for every second since the last call (fractions count), never going above capacity, then takes one token and returns true if at least one whole token is there, or returns false.\n"
    "- available(now) refills the same way and returns the number of whole tokens, without taking one.\n"
    "- If now is earlier than the last time seen (clocks can jump back), add nothing and keep the later time.\n\n"
    "Example: TokenBucket::new(2, 1): at 0 s two try_acquire calls succeed and a third fails; at 1 s one succeeds again.",
    r"""use std::time::Duration;

pub struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_per_sec: f64,
    last: Duration,
}

impl TokenBucket {
    pub fn new(capacity: u32, refill_per_sec: u32) -> Self {
        todo!()
    }

    pub fn try_acquire(&mut self, now: Duration) -> bool {
        todo!()
    }

    pub fn available(&mut self, now: Duration) -> u32 {
        todo!()
    }
}
""",
    r"""use std::time::Duration;

pub struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_per_sec: f64,
    last: Duration,
}

impl TokenBucket {
    pub fn new(capacity: u32, refill_per_sec: u32) -> Self {
        TokenBucket {
            capacity: capacity as f64,
            tokens: capacity as f64,
            refill_per_sec: refill_per_sec as f64,
            last: Duration::ZERO,
        }
    }

    fn refill(&mut self, now: Duration) {
        // saturating_sub gives zero if the clock went backwards, instead of panicking.
        let elapsed = now.saturating_sub(self.last).as_secs_f64();
        self.tokens = (self.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        self.last = self.last.max(now);
    }

    pub fn try_acquire(&mut self, now: Duration) -> bool {
        self.refill(now);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    pub fn available(&mut self, now: Duration) -> u32 {
        self.refill(now);
        self.tokens.floor() as u32
    }
}
""",
    [
        (
            "A burst up to the capacity, then no more",
            'let mut b = TokenBucket::new(3, 1);\nlet t = Duration::ZERO;\nassert!(b.try_acquire(t) && b.try_acquire(t) && b.try_acquire(t), "starts full");\nassert!(!b.try_acquire(t), "the fourth request at the same moment is refused");\nassert_eq!(b.available(t), 0);',
        ),
        (
            "Tokens come back over time, fractions included",
            'let mut b = TokenBucket::new(2, 2);\nassert!(b.try_acquire(Duration::ZERO) && b.try_acquire(Duration::ZERO));\nassert!(!b.try_acquire(Duration::from_millis(250)), "half a token is not enough");\nassert!(b.try_acquire(Duration::from_millis(500)), "after 0.5 s at 2 per second: one token");\nassert!(!b.try_acquire(Duration::from_millis(500)));\nassert_eq!(b.available(Duration::from_millis(1500)), 2);',
        ),
        (
            "Never more than the capacity",
            'let mut b = TokenBucket::new(5, 10);\nassert_eq!(b.available(Duration::from_secs(3600)), 5, "an hour idle still gives only 5");\nlet granted = (0..10).filter(|_| b.try_acquire(Duration::from_secs(3600))).count();\nassert_eq!(granted, 5);',
        ),
        (
            "Each second is counted once",
            'let mut b = TokenBucket::new(1, 1);\nassert!(b.try_acquire(Duration::ZERO));\nassert!(b.try_acquire(Duration::from_secs(1)));\nassert!(!b.try_acquire(Duration::from_secs(1)), "the same second must not refill twice");\nassert_eq!(b.available(Duration::from_secs(1)), 0);',
        ),
        (
            "A clock that jumps back adds nothing",
            'let mut b = TokenBucket::new(2, 1);\nassert_eq!(b.available(Duration::from_secs(10)), 2);\nassert!(b.try_acquire(Duration::from_secs(10)) && b.try_acquire(Duration::from_secs(10)));\nassert!(!b.try_acquire(Duration::from_secs(4)), "going back in time gives no tokens");\nassert!(!b.try_acquire(Duration::from_millis(10_500)), "the later time was kept: only half a second has passed");\nassert!(b.try_acquire(Duration::from_secs(11)));',
        ),
    ],
    [
        ("            tokens: capacity as f64,", "            tokens: 0.0,"),
        (".min(self.capacity);", ";"),
        ("        self.last = self.last.max(now);\n", ""),
        ("        self.last = self.last.max(now);\n", "        self.last = now;\n"),
        ("        if self.tokens >= 1.0 {", "        if self.tokens > 0.0 {"),
    ],
    [
        "Write one private refill(&mut self, now) used by both methods: elapsed seconds times refill_per_sec, added to tokens, capped with .min(self.capacity).",
        "now.saturating_sub(self.last) is zero when the clock went backwards; as_secs_f64() gives fractional seconds.",
        "Remember the later of the two times: self.last = self.last.max(now). A request needs tokens >= 1.0.",
    ],
    "The token bucket is the classic limiter behind API quotas, nginx's limit_req and crates such as governor: capacity is the burst you allow, refill_per_sec the steady rate. Passing the time in, instead of calling Instant::now() inside, makes the logic a pure function of its inputs, so tests run instantly and cover clock jumps. In an async client you would sleep until the next token is due and combine it with a Semaphore for the in-flight limit, which is exactly what the A8.5 project asks for.",
    eid="A8.3c",
    label="",
)

# ---------------------------------------------------------------- A8.4 futures underneath
COUNTING_WAKER = """struct Counter(std::sync::atomic::AtomicUsize);
impl std::task::Wake for Counter {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}
fn poll_once<F: std::future::Future + Unpin>(f: &mut F, w: &std::task::Waker) -> std::task::Poll<F::Output> {
    std::future::Future::poll(std::pin::Pin::new(f), &mut std::task::Context::from_waker(w))
}"""

ex(
    "A8.4",
    "Write a future by hand",
    "Every async fn becomes a value that implements Future. An executor calls its poll method; poll returns Poll::Ready(value) when done, or Poll::Pending after arranging for the waker to be called when it is worth polling again.\n\n"
    "Specification:\n"
    "- Countdown::new(n) is a future that returns Poll::Pending n times and then Poll::Ready(total), where total is how many times it was polled (n + 1).\n"
    "- Each time it returns Pending it must call cx.waker().wake_by_ref() first, saying 'poll me again'. A future that returns Pending without arranging a wake-up is never polled again.\n"
    "- It works with .await inside an async block like any other future.\n\n"
    "Example: Countdown::new(2) is Pending, Pending, then Ready(3), with two wake-ups.",
    r"""use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Countdown {
    left: u32,
    polls: u32,
}

impl Countdown {
    pub fn new(n: u32) -> Self {
        todo!()
    }
}

impl Future for Countdown {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        todo!()
    }
}
""",
    r"""use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Countdown {
    left: u32,
    polls: u32,
}

impl Countdown {
    pub fn new(n: u32) -> Self {
        Countdown { left: n, polls: 0 }
    }
}

impl Future for Countdown {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        // Countdown holds only numbers, so it is Unpin and we can change it through the Pin.
        self.polls += 1;
        if self.left == 0 {
            return Poll::Ready(self.polls);
        }
        self.left -= 1;
        cx.waker().wake_by_ref(); // not done yet: ask to be polled again
        Poll::Pending
    }
}
""",
    [
        (
            "Pending n times, then Ready",
            'let counter = std::sync::Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));\nlet waker = std::task::Waker::from(counter.clone());\nlet mut f = Countdown::new(2);\nassert!(poll_once(&mut f, &waker).is_pending(), "first poll");\nassert!(poll_once(&mut f, &waker).is_pending(), "second poll");\nassert_eq!(poll_once(&mut f, &waker), std::task::Poll::Ready(3), "third poll: Ready(number of polls)");',
        ),
        (
            "Every Pending asks for a wake-up",
            'let counter = std::sync::Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));\nlet waker = std::task::Waker::from(counter.clone());\nlet mut f = Countdown::new(4);\nwhile poll_once(&mut f, &waker).is_pending() {}\nassert_eq!(counter.0.load(std::sync::atomic::Ordering::SeqCst), 4, "one wake-up per Pending, none for Ready");',
        ),
        (
            "Zero is ready at once",
            "let counter = std::sync::Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));\nlet waker = std::task::Waker::from(counter.clone());\nassert_eq!(poll_once(&mut Countdown::new(0), &waker), std::task::Poll::Ready(1));\nassert_eq!(counter.0.load(std::sync::atomic::Ordering::SeqCst), 0);",
        ),
        (
            "Works with .await",
            'let total = block_on(async { Countdown::new(2).await + Countdown::new(0).await });\nassert_eq!(total, 4, "3 polls plus 1 poll");',
        ),
    ],
    [
        ("        cx.waker().wake_by_ref(); // not done yet: ask to be polled again\n", ""),
        ("            return Poll::Ready(self.polls);", "            return Poll::Ready(self.left);"),
        ("        self.polls += 1;\n", ""),
        ("        if self.left == 0 {", "        if self.left <= 1 {"),
    ],
    [
        "Countdown::new(n) stores left: n and polls: 0. Because the struct holds only numbers it is Unpin, so self.left and self.polls can be changed through the Pin directly.",
        "In poll: count the poll first. If left is 0, return Poll::Ready(self.polls).",
        "Otherwise decrease left, call cx.waker().wake_by_ref(), and return Poll::Pending.",
    ],
    "This is all an executor such as Tokio sees: a value with a poll method. An async block compiles to a state machine whose poll polls whatever it is awaiting and returns Pending when that does. The waker is the contract that makes this efficient: Tokio does not poll futures in a loop, it waits until a waker is called (by a socket becoming readable, a timer firing, or here by the future itself). That is why returning Pending without arranging a wake-up makes a task hang forever, and why tokio::task::yield_now is implemented exactly like one step of this Countdown.",
    prelude=ASYNC_PRELUDE + "\n" + COUNTING_WAKER,
    eid="A8.4a",
    label="",
)

POLL_COUNTER = """struct Polls<F> {
    inner: F,
    count: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
impl<F: std::future::Future + Unpin> std::future::Future for Polls<F> {
    type Output = F::Output;
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<F::Output> {
        self.count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::future::Future::poll(std::pin::Pin::new(&mut self.inner), cx)
    }
}
fn counted<F>(inner: F) -> (Polls<F>, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    (Polls { inner, count: count.clone() }, count)
}"""

ex(
    "A8.4",
    "A tiny executor and a timer",
    "Write the two halves of an async runtime: an executor that runs a future to completion without wasting CPU, and a timer future that wakes it from another thread.\n\n"
    "Specification:\n"
    "- block_on(future) polls the future until it is Ready and returns its output. Between polls the thread sleeps with std::thread::park(); the waker it passes in unparks that thread (implement std::task::Wake for a small struct holding a std::thread::Thread). It must not poll in a busy loop.\n"
    "- Delay::new(duration) is a future that completes after the duration. On its first Pending it starts one helper thread that sleeps until the deadline and then calls the waker. A zero duration is ready on the first poll.\n\n"
    "Example: block_on(async { Delay::new(Duration::from_millis(20)).await; 7 }) returns 7 after about 20 ms, polling the future only about twice.",
    r"""use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

pub fn block_on<F: Future>(future: F) -> F::Output {
    todo!()
}

pub struct Delay {
    deadline: Instant,
    started: bool,
}

impl Delay {
    pub fn new(duration: Duration) -> Self {
        todo!()
    }
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        todo!()
    }
}
""",
    r"""use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

/// Wakes the thread that is running block_on.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            // Sleep until a waker unparks us. park can also return early (a spurious wake-up);
            // that only costs one extra poll.
            Poll::Pending => thread::park(),
        }
    }
}

pub struct Delay {
    deadline: Instant,
    started: bool,
}

impl Delay {
    pub fn new(duration: Duration) -> Self {
        Delay {
            deadline: Instant::now() + duration,
            started: false,
        }
    }
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if Instant::now() >= self.deadline {
            return Poll::Ready(());
        }
        if !self.started {
            self.started = true;
            let (deadline, waker) = (self.deadline, cx.waker().clone());
            thread::spawn(move || {
                thread::sleep(deadline.saturating_duration_since(Instant::now()));
                waker.wake();
            });
        }
        Poll::Pending
    }
}
""",
    [
        (
            "Runs a ready future",
            'assert_eq!(block_on(async { 40 + 2 }), 42);\nassert_eq!(block_on(async { "text".len() }), 4);',
        ),
        (
            "Waits for the delay",
            'let start = std::time::Instant::now();\nblock_on(Delay::new(Duration::from_millis(60)));\nassert!(start.elapsed() >= Duration::from_millis(60), "returned after {:?}", start.elapsed());\nlet seven = block_on(async {\n    Delay::new(Duration::from_millis(10)).await;\n    Delay::new(Duration::from_millis(10)).await;\n    7\n});\nassert_eq!(seven, 7, "two delays in a row");',
        ),
        (
            "Sleeps instead of polling in a loop",
            'let (f, polls) = counted(Delay::new(Duration::from_millis(100)));\nblock_on(f);\nlet n = polls.load(std::sync::atomic::Ordering::SeqCst);\nassert!(n <= 5, "the future was polled {n} times in 100 ms; park the thread between polls");',
        ),
        (
            "A zero delay is ready at once",
            "let (f, polls) = counted(Delay::new(Duration::ZERO));\nblock_on(f);\nassert_eq!(polls.load(std::sync::atomic::Ordering::SeqCst), 1);",
        ),
    ],
    [
        ("            Poll::Pending => thread::park(),", "            Poll::Pending => {}"),
        ("                waker.wake();\n", ""),
        (
            "        if Instant::now() >= self.deadline {\n            return Poll::Ready(());\n        }\n",
            "        if self.started && Instant::now() >= self.deadline {\n            return Poll::Ready(());\n        }\n",
        ),
    ],
    [
        "struct ThreadWaker(Thread); impl Wake for ThreadWaker { fn wake(self: Arc<Self>) { self.0.unpark(); } }. Waker::from(Arc::new(ThreadWaker(thread::current()))) turns it into a Waker.",
        "block_on: pin the future with pin!, build a Context from the waker, then loop: Ready returns the value, Pending calls thread::park().",
        "Delay::poll: if now >= deadline return Ready. Otherwise, only the first time, clone cx.waker() into a spawned thread that sleeps until the deadline and calls waker.wake(); then return Pending.",
    ],
    "These forty lines are a real, if minimal, async runtime. Tokio's current-thread runtime has the same shape: poll the task, and when it is Pending go to sleep until a waker fires, except that Tokio sleeps in the operating system's event queue (epoll, kqueue, IOCP) so that one thread can wait on thousands of sockets and timers at once, instead of starting a thread per timer as Delay does. A production timer also re-registers the waker if a later poll brings a different one; tokio::time::Sleep does. Busy polling would pass a correctness test and use a whole CPU core while waiting, which is why the poll-count test is there.",
    prelude=POLL_COUNTER,
    eid="A8.4b",
    label="",
)
