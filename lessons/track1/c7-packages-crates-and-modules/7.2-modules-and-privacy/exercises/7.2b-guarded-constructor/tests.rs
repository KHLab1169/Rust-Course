//! Hidden tests for exercise 7.2b, "Guarded constructor".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A valid address
#[test]
fn case_01() {
    let Some(e) = user::Email::parse("ada@example.com") else {
        panic!("user::Email::parse(\"ada@example.com\") returned None");
    };
    assert_eq!(e.as_str(), "ada@example.com", "as_str() of the parsed address");
}

/// Not an address
#[test]
fn case_02() {
    assert!(user::Email::parse("not an email").is_none(), "user::Email::parse(\"not an email\") should be None");
    assert!(user::Email::parse("ada.example.com").is_none(), "user::Email::parse(\"ada.example.com\") should be None");
    assert!(user::Email::parse("").is_none(), "user::Email::parse(\"\") should be None");
}
