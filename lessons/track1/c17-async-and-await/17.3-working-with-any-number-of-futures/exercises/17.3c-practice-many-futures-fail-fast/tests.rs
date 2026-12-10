//! Hidden tests for exercise 17.3c, "Practice: Many futures, fail fast".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

/// All succeed
#[test]
fn case_01() {
    assert_eq!(block_on(try_all(vec![checked_div(6, 3), checked_div(9, 3)])), Ok(vec![2, 3]));
    let none: Vec<std::future::Ready<Result<i32, String>>> = Vec::new();
    assert_eq!(block_on(try_all(none)), Ok(vec![]));
}

/// First error
#[test]
fn case_02() {
    assert_eq!(block_on(try_all(vec![checked_div(1, 1), checked_div(1, 0), checked_div(4, 2)])), Err("divide by zero".to_string()));
}

/// Stops early
#[test]
fn case_03() {
    use std::cell::Cell;
    let ran = Cell::new(0);
    let task = |v: Result<i32, String>| { let ran = &ran; async move { ran.set(ran.get() + 1); v } };
    let r = block_on(try_all(vec![task(Ok(1)), task(Err("bad".into())), task(Ok(3))]));
    assert_eq!(r, Err("bad".to_string()));
    assert_eq!(ran.get(), 2, "the task after the error must not run");
}
