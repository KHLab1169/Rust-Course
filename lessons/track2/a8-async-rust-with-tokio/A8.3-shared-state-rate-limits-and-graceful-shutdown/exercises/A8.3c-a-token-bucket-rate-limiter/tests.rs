//! Hidden tests for exercise A8.3c, "A token-bucket rate limiter".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A burst up to the capacity, then no more
#[test]
fn case_01() {
    let mut b = TokenBucket::new(3, 1);
    let t = Duration::ZERO;
    assert!(b.try_acquire(t) && b.try_acquire(t) && b.try_acquire(t), "starts full");
    assert!(!b.try_acquire(t), "the fourth request at the same moment is refused");
    assert_eq!(b.available(t), 0);
}

/// Tokens come back over time, fractions included
#[test]
fn case_02() {
    let mut b = TokenBucket::new(2, 2);
    assert!(b.try_acquire(Duration::ZERO) && b.try_acquire(Duration::ZERO));
    assert!(!b.try_acquire(Duration::from_millis(250)), "half a token is not enough");
    assert!(b.try_acquire(Duration::from_millis(500)), "after 0.5 s at 2 per second: one token");
    assert!(!b.try_acquire(Duration::from_millis(500)));
    assert_eq!(b.available(Duration::from_millis(1500)), 2);
}

/// Never more than the capacity
#[test]
fn case_03() {
    let mut b = TokenBucket::new(5, 10);
    assert_eq!(b.available(Duration::from_secs(3600)), 5, "an hour idle still gives only 5");
    let granted = (0..10).filter(|_| b.try_acquire(Duration::from_secs(3600))).count();
    assert_eq!(granted, 5);
}

/// Each second is counted once
#[test]
fn case_04() {
    let mut b = TokenBucket::new(1, 1);
    assert!(b.try_acquire(Duration::ZERO));
    assert!(b.try_acquire(Duration::from_secs(1)));
    assert!(!b.try_acquire(Duration::from_secs(1)), "the same second must not refill twice");
    assert_eq!(b.available(Duration::from_secs(1)), 0);
}

/// A clock that jumps back adds nothing
#[test]
fn case_05() {
    let mut b = TokenBucket::new(2, 1);
    assert_eq!(b.available(Duration::from_secs(10)), 2);
    assert!(b.try_acquire(Duration::from_secs(10)) && b.try_acquire(Duration::from_secs(10)));
    assert!(!b.try_acquire(Duration::from_secs(4)), "going back in time gives no tokens");
    assert!(!b.try_acquire(Duration::from_millis(10_500)), "the later time was kept: only half a second has passed");
    assert!(b.try_acquire(Duration::from_secs(11)));
}
