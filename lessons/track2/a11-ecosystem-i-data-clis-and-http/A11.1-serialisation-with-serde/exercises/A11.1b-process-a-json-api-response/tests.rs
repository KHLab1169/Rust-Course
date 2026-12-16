//! Hidden tests for exercise A11.1b, "Process a JSON API response".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn issue(id: u64, title: &str, labels: &[&str], assignee: Option<&str>) -> Issue {
    Issue { id, title: title.to_string(), labels: labels.iter().map(|l| l.to_string()).collect(), assignee: assignee.map(str::to_string) }
}

/// Only unassigned bugs
#[test]
fn case_01() {
    let issues = [
        issue(1, "Crash on login", &["bug"], None),
        issue(2, "Dark mode", &["feature"], None),
        issue(3, "Typo", &["bug", "docs"], Some("noor")),
        issue(4, "Slow search", &["speed", "bug"], None),
    ];
    assert_eq!(unassigned_bugs(&issues), ["#1 Crash on login", "#4 Slow search"], "two of these four issues are unassigned bugs");
}

/// Labels
#[test]
fn case_02() {
    let issues = [issue(1, "No labels", &[], None), issue(2, "Logging", &["debug"], None)];
    assert!(unassigned_bugs(&issues).is_empty(), "an issue without labels and one labelled debug: got {:?}", unassigned_bugs(&issues));
    assert!(unassigned_bugs(&[]).is_empty(), "no issues should give no titles");
}
