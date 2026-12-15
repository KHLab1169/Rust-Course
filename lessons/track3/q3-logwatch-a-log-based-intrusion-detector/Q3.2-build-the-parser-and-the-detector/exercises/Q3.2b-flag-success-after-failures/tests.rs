//! Hidden tests for exercise Q3.2b, "Flag success after failures".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Success after failures is suspicious
#[test]
fn case_01() {
    let mut d = Detector::new(10, 60);
    d.observe("x", true, 0);
    d.observe("x", true, 3);
    assert_eq!(
        d.observe("x", false, 5),
        Some(Alert { ip: "x".into(), failures: 2, compromised_suspect: true }),
        "a success after two failures"
    );
    assert_eq!(d.observe("x", false, 6), None, "a second success: the history was cleared");
}

/// Clean logins
#[test]
fn case_02() {
    let mut d = Detector::new(10, 60);
    assert_eq!(d.observe("y", false, 5), None, "a success with no failures");
    d.observe("z", true, 1);
    assert_eq!(d.observe("z", false, 2), None, "a success after one failure");
}

/// Old failures don't count
#[test]
fn case_03() {
    let mut d = Detector::new(10, 60);
    d.observe("o", true, 0);
    d.observe("o", true, 10);
    assert_eq!(d.observe("o", false, 65), None, "a success at 65: the failure at 0 is outside the window, the one at 10 alone isn't enough");
}

/// Failure alerts are not suspects
#[test]
fn case_04() {
    let mut d = Detector::new(3, 60);
    d.observe("f", true, 0);
    d.observe("f", true, 1);
    assert_eq!(
        d.observe("f", true, 2),
        Some(Alert { ip: "f".into(), failures: 3, compromised_suspect: false }),
        "three failures with max 3"
    );
}
