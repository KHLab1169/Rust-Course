//! Hidden tests for exercise Q1.2b, "The real HTTP target".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

struct Fail {
    timeout: bool,
    connect: bool,
}

impl Failure for Fail {
    fn is_timeout(&self) -> bool {
        self.timeout
    }
    fn is_connect(&self) -> bool {
        self.connect
    }
}

fn kind_of(timeout: bool, connect: bool) -> (String, std::time::Duration) {
    match outcome(Err(Fail { timeout, connect }), std::time::Duration::from_millis(250)) {
        Outcome::Error { kind, latency } => (kind, latency),
        other => panic!("a failed request should give Outcome::Error, not {other:?}"),
    }
}

/// A reply becomes a Response
#[test]
fn case_01() {
    match outcome::<Fail>(Ok(200), std::time::Duration::from_millis(42)) {
        Outcome::Response { status, latency } => {
            assert_eq!(status, 200, "the status of outcome(Ok(200), 42 ms)");
            assert_eq!(latency, std::time::Duration::from_millis(42), "the latency of outcome(Ok(200), 42 ms)");
        }
        other => panic!("outcome(Ok(200), 42 ms) should be Outcome::Response, not {other:?}"),
    }
}

/// An error status is still a reply
#[test]
fn case_02() {
    for code in [404, 503] {
        match outcome::<Fail>(Ok(code), std::time::Duration::from_millis(5)) {
            Outcome::Response { status, .. } => assert_eq!(status, code, "the status of outcome(Ok({code}), 5 ms)"),
            other => panic!("outcome(Ok({code}), 5 ms): the server replied, so this should be Outcome::Response, not {other:?}"),
        }
    }
}

/// A time-out
#[test]
fn case_03() {
    assert_eq!(kind_of(true, false).0, "timeout", "the kind for a failure whose is_timeout() is true");
}

/// A refused connection
#[test]
fn case_04() {
    assert_eq!(kind_of(false, true).0, "connect", "the kind for a failure whose is_connect() is true");
}

/// Any other failure
#[test]
fn case_05() {
    assert_eq!(kind_of(false, false).0, "other", "the kind for a failure that is neither a time-out nor a connection failure");
}

/// A failure keeps its latency
#[test]
fn case_06() {
    assert_eq!(kind_of(false, true).1, std::time::Duration::from_millis(250), "the latency of a request that failed after 250 ms");
}
