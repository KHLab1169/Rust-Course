//! Hidden tests for exercise A7.2a, "A lock-free ID generator".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One thread
#[test]
fn case_01() {
    let g = IdGen { next: AtomicU64::new(1) };
    assert_eq!((g.next(), g.next(), g.next()), (1, 2, 3), "three calls to next() on an IdGen starting at 1");
    assert_eq!(generate(1, 3), vec![1, 2, 3], "generate(1, 3)");
}

/// Eight threads, all unique
#[test]
fn case_02() {
    let ids = generate(8, 1000);
    assert_eq!(ids.len(), 8000, "the number of ids from generate(8, 1000)");
    let set: HashSet<u64> = ids.iter().copied().collect();
    assert_eq!(set.len(), 8000, "the number of different ids");
    assert_eq!(set, (1..=8000).collect::<HashSet<u64>>(), "the ids should be exactly 1 to 8000");
}

/// No threads
#[test]
fn case_03() {
    assert!(generate(0, 5).is_empty(), "generate(0, 5)");
}
