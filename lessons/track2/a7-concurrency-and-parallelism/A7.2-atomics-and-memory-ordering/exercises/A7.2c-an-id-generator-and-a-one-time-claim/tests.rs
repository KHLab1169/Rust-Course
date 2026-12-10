//! Hidden tests for exercise A7.2c, "An ID generator and a one-time claim".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Ids count up from the start
#[test]
fn case_01() {
    let ids = IdGen::new(100);
    assert_eq!(ids.next(), 100);
    assert_eq!(ids.next(), 101);
    assert_eq!(ids.next(), 102);
    assert_eq!(IdGen::new(0).next(), 0, "a generator starting at 0 hands out 0 first");
}

/// Eight threads never share an id
#[test]
fn case_02() {
    let ids = IdGen::new(1);
    let all: Vec<u64> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..8)
            .map(|_| s.spawn(|| (0..1000).map(|_| ids.next()).collect::<Vec<u64>>()))
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let unique: std::collections::HashSet<u64> = all.iter().copied().collect();
    assert_eq!(unique.len(), 8000, "8,000 ids taken, so 8,000 different ids");
    assert_eq!(unique.iter().max(), Some(&8000), "no id skipped");
}

/// The first claim wins
#[test]
fn case_03() {
    let prize = Prize::new();
    assert_eq!(prize.winner(), None, "unclaimed at first");
    assert_eq!(prize.claim(3), Ok(()));
    assert_eq!(prize.winner(), Some(3));
    assert_eq!(prize.claim(5), Err(3), "later claims learn who won");
    assert_eq!(prize.claim(3), Err(3), "even the winner cannot claim twice");
    assert_eq!(prize.winner(), Some(3));
}

/// Exactly one winner in a race
#[test]
fn case_04() {
    let prize = Prize::default();
    let start = std::sync::Barrier::new(16);
    let results: Vec<Result<(), u32>> = std::thread::scope(|s| {
        let handles: Vec<_> = (1..=16)
            .map(|id| {
                let (prize, start) = (&prize, &start);
                s.spawn(move || {
                    start.wait(); // every thread tries at the same moment
                    prize.claim(id)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "exactly one thread wins");
    let winner = prize.winner().expect("someone won");
    for r in results.iter().filter(|r| r.is_err()) {
        assert_eq!(*r, Err(winner), "every loser sees the same winner");
    }
}
