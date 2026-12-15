//! Hidden tests for exercise 21.1b, "A JSON health endpoint".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The health route
#[test]
fn case_01() {
    let (status, ctype, body) = respond("GET /health HTTP/1.1");
    assert_eq!(status, "200 OK", "the status for GET /health");
    assert_eq!(ctype, "application/json", "the content type for GET /health");
    assert_eq!(body, r#"{"status":"ok"}"#, "the body for GET /health");
}

/// The whole health response
#[test]
fn case_02() {
    assert_eq!(
        response("GET /health HTTP/1.1"),
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 15\r\n\r\n{\"status\":\"ok\"}",
        "response(\"GET /health HTTP/1.1\")"
    );
}

/// The home page
#[test]
fn case_03() {
    assert_eq!(
        response("GET / HTTP/1.1"),
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 15\r\n\r\n<h1>Hello!</h1>",
        "response(\"GET / HTTP/1.1\")"
    );
}

/// Everything else
#[test]
fn case_04() {
    for line in ["GET /nope HTTP/1.1", "POST /health HTTP/1.1"] {
        let r = response(line);
        assert!(r.starts_with("HTTP/1.1 404 NOT FOUND\r\nContent-Type: text/html\r\n"), "response({line:?}) starts {:?}", &r[..r.len().min(50)]);
    }
}
