//! Hidden tests for exercise A5.3a, "A typestate request builder".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// URL only
#[test]
fn case_01() {
    assert_eq!(RequestBuilder::new().url("u").send(), "GET u with 0 headers", "new().url(\"u\").send()");
}

/// Headers before and after the URL
#[test]
fn case_02() {
    let r = RequestBuilder::new().header("Accept", "json").url("https://example.com").header("X-Test", "1");
    assert_eq!(r.send(), "GET https://example.com with 2 headers", "a header before url and one after");
}

/// Headers kept in order
#[test]
fn case_03() {
    let r = RequestBuilder::new().header("A", "1").header("B", "2").url("x");
    let names: Vec<&str> = r.headers.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(names, vec!["A", "B"], "the header names after url");
}
