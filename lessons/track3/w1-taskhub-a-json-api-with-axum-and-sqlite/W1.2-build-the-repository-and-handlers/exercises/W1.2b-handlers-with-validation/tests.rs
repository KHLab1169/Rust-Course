//! Hidden tests for exercise W1.2b, "Handlers with validation".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn refused(raw: &str, what: &str) {
    match validate_title(raw) {
        Err(ApiError::Validation(message)) => assert!(!message.trim().is_empty(), "{what}: the Validation error should carry a message for the client"),
        Err(other) => panic!("{what} should be refused with ApiError::Validation, not {other:?}"),
        Ok(title) => panic!("{what} should be refused, but validate_title returned Ok({title:?})"),
    }
}

/// A title is trimmed
#[test]
fn case_01() {
    match validate_title("  Write tests  ") {
        Ok(title) => assert_eq!(title, "Write tests", "validate_title(\"  Write tests  \")"),
        Err(error) => panic!("validate_title(\"  Write tests  \") should be Ok(\"Write tests\"), not Err({error:?})"),
    }
}

/// An empty or blank title is refused
#[test]
fn case_02() {
    refused("", "an empty title");
    refused("     ", "a title of five spaces");
}

/// 1 and 200 characters are accepted
#[test]
fn case_03() {
    assert!(validate_title("x").is_ok(), "a title of 1 character should be accepted");
    let longest = "x".repeat(200);
    match validate_title(&longest) {
        Ok(title) => assert_eq!(title.len(), 200, "a title of 200 characters comes back whole"),
        Err(error) => panic!("a title of 200 characters should be accepted, not Err({error:?})"),
    }
}

/// 201 characters are refused
#[test]
fn case_04() {
    refused(&"x".repeat(201), "a title of 201 characters");
}

/// Characters, not bytes
#[test]
fn case_05() {
    // each "é" is one character and two bytes
    assert!(validate_title(&"é".repeat(200)).is_ok(), "a title of 200 \"é\" is 200 characters long (400 bytes) and should be accepted");
    refused(&"é".repeat(201), "a title of 201 \"é\"");
}

/// Spaces around a long title don't count
#[test]
fn case_06() {
    let padded = format!("   {}   ", "x".repeat(200));
    match validate_title(&padded) {
        Ok(title) => assert_eq!(title, "x".repeat(200), "200 characters with spaces around them: the trimmed title"),
        Err(error) => panic!("200 characters with spaces around them should be accepted, not Err({error:?})"),
    }
}

/// A validation error is a 422 with its message
#[test]
fn case_07() {
    let (status, message) = status_and_message(&ApiError::Validation("title must not be empty".into()));
    assert_eq!(status, 422, "the status for ApiError::Validation");
    assert_eq!(message, "title must not be empty", "the client gets the validation message");
}

/// An internal error is a 500 that hides the details
#[test]
fn case_08() {
    let (status, message) = status_and_message(&ApiError::Internal("no such table: tasks in /srv/taskhub.db".into()));
    assert_eq!(status, 500, "the status for ApiError::Internal");
    assert!(!message.contains("table") && !message.contains("/srv"), "the details of an internal error are for the log, not the client. Your message: {message}");
    assert!(!message.trim().is_empty(), "an internal error should still tell the client something, such as \"internal error\"");
}
