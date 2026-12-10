//! Hidden tests for exercise 14.2c, "Practice: Bump a version number".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Each part
#[test]
fn case_01() {
    assert_eq!(bump("1.4.2", "patch"), Ok("1.4.3".into()));
    assert_eq!(bump("1.4.2", "minor"), Ok("1.5.0".into()));
    assert_eq!(bump("1.4.2", "major"), Ok("2.0.0".into()));
}

/// Numbers, not digits
#[test]
fn case_02() {
    assert_eq!(bump("0.9.9", "patch"), Ok("0.9.10".into()));
}

/// Invalid versions
#[test]
fn case_03() {
    for v in ["1.4", "1.4.2.0", "1.x.2", ""] {
        assert_eq!(bump(v, "patch"), Err(format!("invalid version: {v}")), "bump({v:?})");
    }
}

/// Unknown part
#[test]
fn case_04() {
    assert_eq!(bump("1.0.0", "huge"), Err("unknown part: huge".into()));
}
