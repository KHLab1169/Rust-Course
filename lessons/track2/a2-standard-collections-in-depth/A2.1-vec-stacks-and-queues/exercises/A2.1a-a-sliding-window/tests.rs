//! Hidden tests for exercise A2.1a, "A sliding window".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn close(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

/// Window of 3
#[test]
fn case_01() {
    let got = moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3);
    assert!(close(&got, &[2.0, 3.0, 4.0]), "moving_average of 1..=5 with window 3 gave {got:?}");
}

/// Window of 2
#[test]
fn case_02() {
    let got = moving_average(&[1.0, 2.0, 3.0, 4.0], 2);
    assert!(close(&got, &[1.5, 2.5, 3.5]), "moving_average of 1..=4 with window 2 gave {got:?}");
    let got = moving_average(&[10.0, 0.0, 10.0, 0.0], 2);
    assert!(close(&got, &[5.0, 5.0, 5.0]), "moving_average of 10, 0, 10, 0 with window 2 gave {got:?}");
}

/// Too few values
#[test]
fn case_03() {
    assert!(moving_average(&[1.0], 3).is_empty(), "moving_average of one value with window 3");
    assert!(moving_average(&[], 1).is_empty(), "moving_average of no values");
}

/// Window of 1
#[test]
fn case_04() {
    let got = moving_average(&[4.0, -2.0, 7.5], 1);
    assert!(close(&got, &[4.0, -2.0, 7.5]), "moving_average with window 1 gave {got:?}");
}
