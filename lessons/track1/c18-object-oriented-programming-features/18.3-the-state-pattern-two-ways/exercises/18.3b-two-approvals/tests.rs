//! Hidden tests for exercise 18.3b, "Two approvals".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Two approvals publish
#[test]
fn case_01() {
    let mut d = Post::new();
    d.add_text("Two reviewers agree");
    let post = d.request_review().approve().approve();
    assert_eq!(post.content(), "Two reviewers agree", "content after review and two approvals");
}

/// Rejected in review
#[test]
fn case_02() {
    let mut d = Post::new();
    d.add_text("first try");
    let mut d = d.request_review().reject();
    d.add_text(", second try");
    let post = d.request_review().approve().approve();
    assert_eq!(post.content(), "first try, second try", "content after a rejection in review, more text, and two approvals");
}

/// Rejected after one approval
#[test]
fn case_03() {
    let mut d = Post::new();
    d.add_text("almost");
    let mut d = d.request_review().approve().reject();
    d.add_text(" there");
    let post = d.request_review().approve().approve();
    assert_eq!(post.content(), "almost there", "content after a rejection with one approval, more text, and two approvals");
}
