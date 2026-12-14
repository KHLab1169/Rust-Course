//! Hidden tests for exercise 10.4b, "Summaries for a list".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn email(from: &str, subject: &str) -> Email {
    Email { from: String::from(from), subject: String::from(subject) }
}

/// One summary
#[test]
fn case_01() {
    assert_eq!(email("Alice", "Invoice received").summarize(), "Alice: Invoice received", "summarize");
}

/// A digest of two
#[test]
fn case_02() {
    let inbox = [email("Alice", "Invoice received"), email("GitHub", "New star")];
    assert_eq!(digest(&inbox), "Alice: Invoice received\nGitHub: New star", "digest of two emails");
}

/// One or none
#[test]
fn case_03() {
    assert_eq!(digest(&[email("Ada", "Hi")]), "Ada: Hi", "digest of one email");
    let none: [Email; 0] = [];
    assert_eq!(digest(&none), "", "digest of no emails");
}
