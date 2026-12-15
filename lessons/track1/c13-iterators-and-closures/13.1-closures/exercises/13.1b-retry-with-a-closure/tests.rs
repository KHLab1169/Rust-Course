//! Hidden tests for exercise 13.1b, "Retry with a closure".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Succeeds on the third try
#[test]
fn case_01() {
    let mut calls = 0;
    let r: Result<u32, &str> = retry(5, || {
        calls += 1;
        if calls < 3 { Err("not yet") } else { Ok(calls) }
    });
    assert_eq!(r, Ok(3), "retry(5, ...) with a closure that fails twice");
    assert_eq!(calls, 3, "calls to op: retry should stop as soon as op succeeds");
}

/// Gives up with the last error
#[test]
fn case_02() {
    let mut calls = 0;
    let r: Result<(), u32> = retry(3, || {
        calls += 1;
        Err(calls)
    });
    assert_eq!(r, Err(3), "retry(3, ...) with a closure returning Err(1), Err(2), Err(3)");
    assert_eq!(calls, 3, "calls to op");
}

/// Works the first time
#[test]
fn case_03() {
    let mut calls = 0;
    let r: Result<&str, ()> = retry(4, || {
        calls += 1;
        Ok("first")
    });
    assert_eq!(r, Ok("first"), "retry(4, ...) with a closure that succeeds at once");
    assert_eq!(calls, 1, "calls to op");
}

/// One attempt
#[test]
fn case_04() {
    let mut calls = 0;
    let r: Result<(), u32> = retry(1, || {
        calls += 1;
        Err(calls)
    });
    assert_eq!(r, Err(1), "retry(1, ...) with a closure that fails");
    assert_eq!(calls, 1, "calls to op");
}
