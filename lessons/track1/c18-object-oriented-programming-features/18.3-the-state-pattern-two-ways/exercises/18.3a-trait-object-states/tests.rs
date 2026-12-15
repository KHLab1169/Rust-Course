//! Hidden tests for exercise 18.3a, "Trait-object states".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Draft, review, publish
#[test]
fn case_01() {
    let mut p = Post::new();
    p.add_text("hello");
    assert_eq!(p.content(), "", "content of a draft");
    p.request_review();
    assert_eq!(p.content(), "", "content while in review");
    p.approve();
    assert_eq!(p.content(), "hello", "content once approved");
}

/// Approving a draft does nothing
#[test]
fn case_02() {
    let mut p = Post::new();
    p.add_text("too soon");
    p.approve();
    assert_eq!(p.content(), "", "content of a draft that was approved without review");
    p.request_review();
    p.approve();
    assert_eq!(p.content(), "too soon", "content after review and approval");
}

/// Published stays published
#[test]
fn case_03() {
    let mut p = Post::new();
    p.add_text("done");
    p.request_review();
    p.approve();
    p.request_review();
    p.approve();
    assert_eq!(p.content(), "done", "content after more calls on a published post");
}
