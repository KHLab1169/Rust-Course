//! Hidden tests for exercise A10.1a, "Test a retrying client".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

struct Fake {
    calls: std::cell::Cell<u32>,
    failures: u32,
}

impl Transport for Fake {
    fn get(&self, url: &str) -> Result<String, String> {
        self.calls.set(self.calls.get() + 1);
        let n = self.calls.get();
        if n <= self.failures { Err(format!("503 on call {n}")) } else { Ok(format!("body of {url}")) }
    }
}

fn fake(failures: u32) -> Fake {
    Fake { calls: std::cell::Cell::new(0), failures }
}

/// Succeeds after two failures
#[test]
fn case_01() {
    let t = fake(2);
    assert_eq!(fetch_with_retry(&t, "u", 5), Ok("body of u".to_string()), "fetch_with_retry with 5 attempts on a fake that fails twice");
    assert_eq!(t.calls.get(), 3, "calls made: it should stop at the first success");
}

/// Gives up with the last error
#[test]
fn case_02() {
    let t = fake(10);
    assert_eq!(fetch_with_retry(&t, "u", 3), Err("503 on call 3".to_string()), "fetch_with_retry with 3 attempts on a fake that keeps failing");
    assert_eq!(t.calls.get(), 3, "calls made");
}

/// First try
#[test]
fn case_03() {
    let t = fake(0);
    assert_eq!(fetch_with_retry(&t, "home", 4), Ok("body of home".to_string()), "fetch_with_retry on a fake that works at once");
    assert_eq!(t.calls.get(), 1, "calls made");
}

/// No attempts
#[test]
fn case_04() {
    let t = fake(0);
    assert_eq!(fetch_with_retry(&t, "u", 0), Err("no attempts made".to_string()), "fetch_with_retry with 0 attempts");
    assert_eq!(t.calls.get(), 0, "calls made");
}
