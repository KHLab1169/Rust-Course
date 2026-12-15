//! Hidden tests for exercise Q3.2a, "The sliding-window detector".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn det() -> Detector {
    Detector::new(Rule { max_failures: 3, window_secs: 60 })
}

/// A burst alerts once
#[test]
fn case_01() {
    let mut d = det();
    assert_eq!(d.observe("a", true, 0), None, "first failure");
    assert_eq!(d.observe("a", true, 10), None, "second failure");
    assert_eq!(d.observe("a", true, 20), Some(Alert { ip: "a".into(), failures: 3, first: 0, last: 20 }), "third failure in 60 seconds");
    assert_eq!(d.observe("a", true, 21), None, "a fourth failure right after the alert: the window was cleared");
}

/// A slow trickle never alerts
#[test]
fn case_02() {
    let mut d = det();
    for ts in [0, 70, 140, 210, 280] {
        assert_eq!(d.observe("b", true, ts), None, "a failure at {ts}, 70 seconds after the last");
    }
}

/// Exactly the window apart
#[test]
fn case_03() {
    let mut d = det();
    d.observe("e", true, 0);
    d.observe("e", true, 30);
    assert_eq!(d.observe("e", true, 60), None, "failures at 0, 30 and 60: the one at 0 is a full window old");
    assert_eq!(
        d.observe("e", true, 61),
        Some(Alert { ip: "e".into(), failures: 3, first: 30, last: 61 }),
        "a failure at 61 makes three within the window"
    );
}

/// A success resets
#[test]
fn case_04() {
    let mut d = det();
    d.observe("c", true, 0);
    d.observe("c", true, 5);
    assert_eq!(d.observe("c", false, 6), None, "a success");
    assert_eq!(d.observe("c", true, 7), None, "the first failure after the success");
}

/// Each IP on its own
#[test]
fn case_05() {
    let mut d = det();
    d.observe("x", true, 0);
    d.observe("y", true, 1);
    d.observe("x", true, 2);
    assert_eq!(d.observe("y", true, 3), None, "y's second failure: x's don't count");
    assert!(d.observe("x", true, 4).is_some(), "x's third failure");
}
