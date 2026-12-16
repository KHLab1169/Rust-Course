//! Hidden tests for exercise A8.5a, "The concurrent core, tested with a fake".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// The newest check finishes first, so results arrive out of order.
#[derive(Default)]
struct Fake {
    running: Vec<(usize, Status)>,
    started: usize,
    peak: usize,
}

impl Running for Fake {
    fn start(&mut self, index: usize, url: &str) {
        let status = if url.contains("missing") {
            Status::Broken(404)
        } else if url.contains("slow") {
            Status::TimedOut
        } else {
            Status::Ok(200)
        };
        self.running.push((index, status));
        self.started += 1;
        self.peak = self.peak.max(self.running.len());
    }
    fn in_flight(&self) -> usize {
        self.running.len()
    }
    async fn next_done(&mut self) -> Option<(usize, Status)> {
        self.running.pop()
    }
}
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

fn check(urls: &[&str], concurrency: usize) -> (Vec<(String, Status)>, Fake) {
    let mut fake = Fake::default();
    let results = block_on(check_limited(&mut fake, urls.iter().map(|url| url.to_string()).collect(), concurrency));
    (results, fake)
}

fn pair(url: &str, status: Status) -> (String, Status) {
    (url.to_string(), status)
}

/// Results in input order
#[test]
fn case_01() {
    let (results, _) = check(&["a/missing", "b", "c/slow", "d"], 4);
    let expected = [pair("a/missing", Status::Broken(404)), pair("b", Status::Ok(200)), pair("c/slow", Status::TimedOut), pair("d", Status::Ok(200))];
    assert_eq!(results, expected, "four URLs with a concurrency of 4, where the last one finishes first");
    let (results, _) = check(&["a", "b/missing", "c", "d/slow", "e"], 2);
    let expected = [pair("a", Status::Ok(200)), pair("b/missing", Status::Broken(404)), pair("c", Status::Ok(200)), pair("d/slow", Status::TimedOut), pair("e", Status::Ok(200))];
    assert_eq!(results, expected, "five URLs with a concurrency of 2");
}

/// The limit
#[test]
fn case_02() {
    let urls = ["u"; 30];
    for limit in [1, 4] {
        let (results, fake) = check(&urls, limit);
        assert_eq!(results.len(), 30, "the number of results for 30 URLs with a concurrency of {limit}");
        assert!(fake.peak <= limit, "with a concurrency of {limit}, {} checks were in flight at once", fake.peak);
        assert!(fake.peak == limit, "with a concurrency of {limit} and 30 URLs, only {} checks were in flight at once: start more before waiting", fake.peak);
    }
}

/// A concurrency of 0
#[test]
fn case_03() {
    let (results, fake) = check(&["a", "b"], 0);
    assert_eq!(results, [pair("a", Status::Ok(200)), pair("b", Status::Ok(200))], "two URLs with a concurrency of 0, which counts as 1");
    assert_eq!(fake.peak, 1, "the most checks in flight with a concurrency of 0");
}

/// Repeated URLs and an empty list
#[test]
fn case_04() {
    let (results, fake) = check(&["a", "b/missing", "a"], 3);
    assert_eq!(results, [pair("a", Status::Ok(200)), pair("b/missing", Status::Broken(404)), pair("a", Status::Ok(200))], "a list with the same URL twice");
    assert_eq!(fake.started, 3, "the number of checks started for that list");
    assert!(check(&[], 3).0.is_empty(), "an empty list should give an empty result");
}
