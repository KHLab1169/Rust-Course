//! Hidden tests for exercise 20.1b, "A global counter".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counts calls
#[test]
fn case_01() {
    let before = calls();
    for _ in 0..5 {
        tracked();
    }
    assert_eq!(calls() - before, 5, "how much calls() grew after five calls to tracked()");
}

/// Counts calls from every thread
#[test]
fn case_02() {
    let before = calls();
    let handles: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..100 {
                    tracked();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(calls() - before, 400, "how much calls() grew after 4 threads called tracked() 100 times each");
}
