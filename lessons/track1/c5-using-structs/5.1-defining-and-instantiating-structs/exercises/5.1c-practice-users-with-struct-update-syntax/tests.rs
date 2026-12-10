//! Hidden tests for exercise 5.1c, "Practice: Users with struct update syntax".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// New user
#[test]
fn case_01() {
    let u = new_user("Ada".into(), "ada@example.com".into());
    assert_eq!(u, User { name: "Ada".into(), email: "ada@example.com".into(), active: true, logins: 0 });
}

/// Deactivated
#[test]
fn case_02() {
    let mut u = new_user("Ben".into(), "ben@example.com".into());
    u.logins = 7;
    let d = deactivated(u);
    assert!(!d.active, "deactivated should set active to false");
    assert_eq!((d.name.as_str(), d.email.as_str(), d.logins), ("Ben", "ben@example.com", 7), "Keep the other fields");
}
