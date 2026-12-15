//! Hidden tests for exercise 19.2a, "HTTP status classifier".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Success
#[test]
fn case_01() {
    assert_eq!(describe(200), "OK", "describe(200)");
    assert_eq!(describe(201), "success 201", "describe(201)");
    assert_eq!(describe(299), "success 299", "describe(299)");
}

/// Redirects
#[test]
fn case_02() {
    assert_eq!(describe(301), "redirect", "describe(301)");
    assert_eq!(describe(302), "redirect", "describe(302)");
    assert_eq!(describe(307), "other redirect", "describe(307)");
    assert_eq!(describe(300), "other redirect", "describe(300)");
}

/// Client errors
#[test]
fn case_03() {
    assert_eq!(describe(404), "not found", "describe(404)");
    assert_eq!(describe(418), "client error", "describe(418)");
    assert_eq!(describe(400), "client error", "describe(400)");
}

/// Server errors and the rest
#[test]
fn case_04() {
    assert_eq!(describe(503), "server error 503", "describe(503)");
    assert_eq!(describe(599), "server error 599", "describe(599)");
    assert_eq!(describe(600), "unknown", "describe(600)");
    assert_eq!(describe(99), "unknown", "describe(99)");
}
