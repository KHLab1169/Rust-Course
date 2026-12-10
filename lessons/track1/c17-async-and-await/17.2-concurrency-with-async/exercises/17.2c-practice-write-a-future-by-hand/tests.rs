//! Hidden tests for exercise 17.2c, "Practice: Write a future by hand".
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

/// Ready eventually
#[test]
fn case_01() {
    assert_eq!(block_on(Countdown::new(3)), "liftoff");
}

/// Counts polls
#[test]
fn case_02() {
    let mut c = std::pin::pin!(Countdown::new(3));
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    let mut results = Vec::new();
    loop {
        match c.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(v) => { results.push(v); break; }
            std::task::Poll::Pending => results.push("pending"),
        }
    }
    assert_eq!(results, vec!["pending", "pending", "pending", "liftoff"]);
    assert_eq!(c.polls, 4);
}

/// Zero
#[test]
fn case_03() {
    let mut c = std::pin::pin!(Countdown::new(0));
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    assert_eq!(c.as_mut().poll(&mut cx), std::task::Poll::Ready("liftoff"));
}
