//! Hidden tests for exercise 10.4x, "Weekly challenge: A generic maximum and a trait with a default".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Numbers
#[test]
fn case_01() {
    assert_eq!(largest(&[3, 9, 2]), Some(&9));
    assert_eq!(largest(&[1.5, -2.0]), Some(&1.5));
}

/// Strings and empty
#[test]
fn case_02() {
    assert_eq!(largest(&["pear", "apple"]), Some(&"pear"));
    let empty: [i32; 0] = [];
    assert_eq!(largest(&empty), None);
}

/// Default describe
#[test]
fn case_03() {
    let d = Dog { name: "Rex".to_string() };
    assert_eq!(d.describe(), "This is Rex.");
}

/// Overridden describe
#[test]
fn case_04() {
    let r = Robot { model: "R2".to_string() };
    assert_eq!(r.name(), "R2");
    assert_eq!(r.describe(), "Beep. I am R2.");
}
