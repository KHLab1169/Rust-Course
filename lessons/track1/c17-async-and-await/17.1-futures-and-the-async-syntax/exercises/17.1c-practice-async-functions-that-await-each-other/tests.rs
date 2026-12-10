//! Hidden tests for exercise 17.1c, "Practice: Async functions that await each other".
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

/// Tax
#[test]
fn case_01() {
    assert_eq!(block_on(price_with_tax(1000)), 1150);
    assert_eq!(block_on(price_with_tax(99)), 113, "99 * 1.15 = 113.85, rounded down");
}

/// Basket
#[test]
fn case_02() {
    assert_eq!(block_on(basket_total(vec![1000, 200])), 1380);
    assert_eq!(block_on(basket_total(vec![])), 0);
}

/// First over the limit
#[test]
fn case_03() {
    assert_eq!(block_on(first_over(vec![100, 900, 2000], 1000)), Some(900), "900 with tax is 1035");
    assert_eq!(block_on(first_over(vec![1, 2], 1000)), None);
}

/// Futures are lazy
#[test]
fn case_04() {
    let fut = basket_total(vec![1000]);
    let _ = &fut;
    assert_eq!(block_on(fut), 1150);
}
