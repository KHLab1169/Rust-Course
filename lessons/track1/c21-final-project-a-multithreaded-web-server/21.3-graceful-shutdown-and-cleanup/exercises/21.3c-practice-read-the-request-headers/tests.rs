//! Hidden tests for exercise 21.3c, "Practice: Read the request headers".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Headers
#[test]
fn case_01() {
    let h = parse_headers("GET / HTTP/1.1\r\nHost: example.com\r\nAccept: */*\r\n\r\n").unwrap();
    assert_eq!(h.get("host").map(String::as_str), Some("example.com"));
    assert_eq!(h.get("accept").map(String::as_str), Some("*/*"));
    assert_eq!(h.len(), 2);
}

/// Stops at the body
#[test]
fn case_02() {
    let h = parse_headers("POST /x HTTP/1.1\nContent-Type: text/plain\n\nnot: a header").unwrap();
    assert_eq!(h.len(), 1, "got {h:?}");
}

/// Repeated headers
#[test]
fn case_03() {
    let h = parse_headers("GET / HTTP/1.1\r\nCookie: a=1\r\ncookie: b=2\r\n\r\n").unwrap();
    assert_eq!(h["cookie"], "a=1, b=2");
}

/// Bad header
#[test]
fn case_04() {
    assert_eq!(parse_headers("GET / HTTP/1.1\r\nnonsense\r\n\r\n"), Err("bad header: nonsense".to_string()));
}
