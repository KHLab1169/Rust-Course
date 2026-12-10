//! Hidden tests for exercise A8.4a, "Write a future by hand".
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
struct Counter(std::sync::atomic::AtomicUsize);
impl std::task::Wake for Counter {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}
fn poll_once<F: std::future::Future + Unpin>(f: &mut F, w: &std::task::Waker) -> std::task::Poll<F::Output> {
    std::future::Future::poll(std::pin::Pin::new(f), &mut std::task::Context::from_waker(w))
}

/// Pending n times, then Ready
#[test]
fn case_01() {
    let counter = std::sync::Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    let waker = std::task::Waker::from(counter.clone());
    let mut f = Countdown::new(2);
    assert!(poll_once(&mut f, &waker).is_pending(), "first poll");
    assert!(poll_once(&mut f, &waker).is_pending(), "second poll");
    assert_eq!(poll_once(&mut f, &waker), std::task::Poll::Ready(3), "third poll: Ready(number of polls)");
}

/// Every Pending asks for a wake-up
#[test]
fn case_02() {
    let counter = std::sync::Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    let waker = std::task::Waker::from(counter.clone());
    let mut f = Countdown::new(4);
    while poll_once(&mut f, &waker).is_pending() {}
    assert_eq!(counter.0.load(std::sync::atomic::Ordering::SeqCst), 4, "one wake-up per Pending, none for Ready");
}

/// Zero is ready at once
#[test]
fn case_03() {
    let counter = std::sync::Arc::new(Counter(std::sync::atomic::AtomicUsize::new(0)));
    let waker = std::task::Waker::from(counter.clone());
    assert_eq!(poll_once(&mut Countdown::new(0), &waker), std::task::Poll::Ready(1));
    assert_eq!(counter.0.load(std::sync::atomic::Ordering::SeqCst), 0);
}

/// Works with .await
#[test]
fn case_04() {
    let total = block_on(async { Countdown::new(2).await + Countdown::new(0).await });
    assert_eq!(total, 4, "3 polls plus 1 poll");
}
