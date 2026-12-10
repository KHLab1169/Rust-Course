//! Hidden tests for exercise 2.2c, "Practice: Dice without a crate".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Next seed
#[test]
fn case_01() {
    assert_eq!(next_seed(0), 1442695040888963407, "next_seed(0)");
    assert_eq!(next_seed(1), 7806831264735756412, "next_seed(1)");
}

/// No overflow panic
#[test]
fn case_02() {
    let _ = next_seed(u64::MAX);
}

/// Rolls
#[test]
fn case_03() {
    assert_eq!(roll(0), 6, "roll(0)");
    let mut seed = 7;
    for _ in 0..1000 {
        let r = roll(seed);
        assert!((1..=6).contains(&r), "roll gave {r}");
        seed = next_seed(seed);
    }
}

/// Every face appears
#[test]
fn case_04() {
    let mut seen = [false; 6];
    let mut seed = 42;
    for _ in 0..200 {
        seen[(roll(seed) - 1) as usize] = true;
        seed = next_seed(seed);
    }
    assert!(seen.iter().all(|&s| s), "some die faces never came up: {seen:?}");
}
