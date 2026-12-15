//! Hidden tests for exercise A2.2b, "Group by a composite key".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

const RUNS: [(&str, &str, bool); 4] = [("login", "ios", true), ("login", "android", false), ("login", "ios", true), ("pay", "web", false)];

fn key(suite: &str, platform: &str) -> (String, String) {
    (suite.to_string(), platform.to_string())
}

/// Counts per suite and platform
#[test]
fn case_01() {
    let t = tally(&RUNS);
    assert_eq!(t.len(), 3, "the number of suite and platform pairs");
    assert_eq!(t[&key("login", "ios")], (2, 0), "login on ios: (passed, failed)");
    assert_eq!(t[&key("login", "android")], (0, 1), "login on android: (passed, failed)");
    assert_eq!(t[&key("pay", "web")], (0, 1), "pay on web: (passed, failed)");
}

/// Passes and failures together
#[test]
fn case_02() {
    let t = tally(&[("a", "x", true), ("a", "x", false), ("a", "x", false)]);
    assert_eq!(t[&key("a", "x")], (1, 2), "a on x after one pass and two failures");
}

/// Failing combinations, sorted
#[test]
fn case_03() {
    assert_eq!(
        failing(&RUNS),
        vec![(key("login", "android"), (0, 1)), (key("pay", "web"), (0, 1))],
        "failing for the four example results"
    );
}

/// No results
#[test]
fn case_04() {
    assert!(tally(&[]).is_empty(), "tally of no results");
    assert!(failing(&[]).is_empty(), "failing of no results");
}
