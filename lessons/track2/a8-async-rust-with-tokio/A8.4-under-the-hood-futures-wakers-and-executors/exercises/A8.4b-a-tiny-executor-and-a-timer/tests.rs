//! Hidden tests for exercise A8.4b, "A tiny executor and a timer".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

struct Polls<F> {
    inner: F,
    count: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
impl<F: std::future::Future + Unpin> std::future::Future for Polls<F> {
    type Output = F::Output;
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<F::Output> {
        self.count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::future::Future::poll(std::pin::Pin::new(&mut self.inner), cx)
    }
}
fn counted<F>(inner: F) -> (Polls<F>, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    (Polls { inner, count: count.clone() }, count)
}

/// Runs a ready future
#[test]
fn case_01() {
    assert_eq!(block_on(async { 40 + 2 }), 42);
    assert_eq!(block_on(async { "text".len() }), 4);
}

/// Waits for the delay
#[test]
fn case_02() {
    let start = std::time::Instant::now();
    block_on(Delay::new(Duration::from_millis(60)));
    assert!(start.elapsed() >= Duration::from_millis(60), "returned after {:?}", start.elapsed());
    let seven = block_on(async {
        Delay::new(Duration::from_millis(10)).await;
        Delay::new(Duration::from_millis(10)).await;
        7
    });
    assert_eq!(seven, 7, "two delays in a row");
}

/// Sleeps instead of polling in a loop
#[test]
fn case_03() {
    let (f, polls) = counted(Delay::new(Duration::from_millis(100)));
    block_on(f);
    let n = polls.load(std::sync::atomic::Ordering::SeqCst);
    assert!(n <= 5, "the future was polled {n} times in 100 ms; park the thread between polls");
}

/// A zero delay is ready at once
#[test]
fn case_04() {
    let (f, polls) = counted(Delay::new(Duration::ZERO));
    block_on(f);
    assert_eq!(polls.load(std::sync::atomic::Ordering::SeqCst), 1);
}
