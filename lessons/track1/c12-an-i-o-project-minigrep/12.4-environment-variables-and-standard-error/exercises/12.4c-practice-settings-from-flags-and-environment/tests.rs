//! Hidden tests for exercise 12.4c, "Practice: Settings from flags and environment".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Environment only
#[test]
fn case_01() {
    let mut env = HashMap::new();
    assert!(!ignore_case(&["q", "f"], &env), "Nothing set: case-sensitive");
    env.insert("IGNORE_CASE".to_string(), "1".to_string());
    assert!(ignore_case(&["q", "f"], &env));
}

/// Flag beats environment
#[test]
fn case_02() {
    let env = HashMap::from([("IGNORE_CASE".to_string(), "1".to_string())]);
    assert!(!ignore_case(&["q", "f", "--case-sensitive"], &env));
    assert!(ignore_case(&["--ignore-case"], &HashMap::new()));
}

/// Last flag wins
#[test]
fn case_03() {
    assert!(!ignore_case(&["--ignore-case", "--case-sensitive"], &HashMap::new()));
    assert!(ignore_case(&["--case-sensitive", "--ignore-case"], &HashMap::new()));
}

/// Zero and empty are off
#[test]
fn case_04() {
    for v in ["0", ""] {
        let env = HashMap::from([("IGNORE_CASE".to_string(), v.to_string())]);
        assert!(!ignore_case(&["q"], &env), "IGNORE_CASE={v:?} should be off");
    }
}
