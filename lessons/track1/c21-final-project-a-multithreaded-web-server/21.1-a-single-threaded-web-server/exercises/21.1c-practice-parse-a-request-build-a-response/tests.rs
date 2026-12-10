//! Hidden tests for exercise 21.1c, "Practice: Parse a request, build a response".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Request line
#[test]
fn case_01() {
    assert_eq!(parse_request_line("GET / HTTP/1.1"), Some(("GET", "/")));
    assert_eq!(parse_request_line("POST /api/tasks HTTP/1.1"), Some(("POST", "/api/tasks")));
}

/// Bad request lines
#[test]
fn case_02() {
    assert_eq!(parse_request_line("GET /"), None);
    assert_eq!(parse_request_line("GET / FTP"), None);
    assert_eq!(parse_request_line(""), None);
}

/// Response
#[test]
fn case_03() {
    assert_eq!(response(200, "hi"), "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi");
    assert_eq!(response(404, ""), "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
}

/// Length in bytes
#[test]
fn case_04() {
    assert!(response(200, "é").contains("Content-Length: 2\r\n"), "é is 2 bytes in UTF-8");
    assert!(response(500, "x").starts_with("HTTP/1.1 500 Internal Server Error"));
}
