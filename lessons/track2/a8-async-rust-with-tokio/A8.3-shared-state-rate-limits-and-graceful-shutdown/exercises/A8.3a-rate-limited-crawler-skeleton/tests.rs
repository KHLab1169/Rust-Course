//! Hidden tests for exercise A8.3a, "Rate-limited crawler skeleton".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Goes up and down
#[test]
fn case_01() {
    let gauge = Gauge::default();
    gauge.start();
    gauge.start();
    gauge.finish();
    gauge.start();
    assert_eq!(gauge.max(), 2, "max() after start, start, finish, start");
    gauge.start();
    assert_eq!(gauge.max(), 3, "max() after one more start");
}

/// The max stays
#[test]
fn case_02() {
    let gauge = Gauge::default();
    for _ in 0..4 {
        gauge.start();
    }
    for _ in 0..4 {
        gauge.finish();
    }
    assert_eq!(gauge.max(), 4, "max() after 4 starts and 4 finishes");
    gauge.start();
    assert_eq!(gauge.max(), 4, "max() after 4 starts, 4 finishes and 1 start");
}

/// From many threads
#[test]
fn case_03() {
    let gauge = Gauge::default();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..20_000 {
                    gauge.start();
                    gauge.finish();
                }
            });
        }
    });
    assert!((1..=8).contains(&gauge.max()), "8 threads that each run one fetch at a time can't have {} at once", gauge.max());
    for _ in 0..9 {
        gauge.start();
    }
    assert_eq!(gauge.max(), 9, "max() after 9 starts, once the threads have finished everything they started");
}
