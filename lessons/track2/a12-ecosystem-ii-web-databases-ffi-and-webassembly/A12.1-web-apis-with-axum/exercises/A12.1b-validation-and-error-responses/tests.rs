//! Hidden tests for exercise A12.1b, "Validation and error responses".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn refused(text: &str, what: &str) {
    match validate(text) {
        Ok(()) => panic!("{what} should be refused, but validate returned Ok"),
        Err(ApiError::Validation(message)) => assert!(!message.trim().is_empty(), "the error for {what} needs a message for the client"),
    }
}

/// Empty text
#[test]
fn case_01() {
    refused("", "an empty text");
    refused("  \t\n ", "a text of only spaces");
    assert_eq!(validate("ok"), Ok(()), "validate(\"ok\")");
}

/// The longest text
#[test]
fn case_02() {
    assert_eq!(validate(&"x".repeat(280)), Ok(()), "a text of exactly 280 characters");
    refused(&"x".repeat(281), "a text of 281 characters");
}

/// Characters, not bytes
#[test]
fn case_03() {
    assert_eq!(validate(&"é".repeat(280)), Ok(()), "280 accented letters, which are 560 bytes");
    refused(&"é".repeat(281), "a text of 281 accented letters");
}

/// The status code
#[test]
fn case_04() {
    assert_eq!(ApiError::Validation("bad".into()).status(), 422, "status() of a Validation error");
}
