//! Hidden tests for exercise A8.1a, "Bounded fan-out".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

#[derive(Default)]
struct Fake {
    running: Vec<u64>,
    started: Vec<u64>,
    peak: usize,
}

impl Jobs for Fake {
    fn spawn(&mut self, id: u64) {
        self.running.push(id);
        self.started.push(id);
        self.peak = self.peak.max(self.running.len());
    }
    fn running(&self) -> usize {
        self.running.len()
    }
    async fn join_next(&mut self) -> Option<u64> {
        // The newest job finishes first, so results don't come back in the order they started.
        self.running.pop().map(|id| id * id)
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

fn run(jobs: u64, limit: usize) -> (Vec<u64>, Fake) {
    let mut fake = Fake::default();
    let mut results = block_on(run_bounded(&mut fake, jobs, limit));
    results.sort();
    (results, fake)
}

/// Every result is collected
#[test]
fn case_01() {
    let (results, fake) = run(50, 5);
    assert_eq!(fake.started, (0..50).collect::<Vec<u64>>(), "the ids that were started, with 50 jobs and a limit of 5");
    assert_eq!(results, (0..50).map(|id| id * id).collect::<Vec<u64>>(), "the sorted results, with 50 jobs and a limit of 5");
}

/// Never above the limit
#[test]
fn case_02() {
    for limit in [1, 3, 5] {
        let (_, fake) = run(20, limit);
        assert!(fake.peak <= limit, "with a limit of {limit}, {} jobs ran at once", fake.peak);
        assert!(fake.peak == limit, "with a limit of {limit} and 20 jobs, only {} ran at once: start more before waiting", fake.peak);
    }
}

/// Fewer jobs than the limit
#[test]
fn case_03() {
    let (results, fake) = run(3, 10);
    assert_eq!(results, [0, 1, 4], "the sorted results, with 3 jobs and a limit of 10");
    assert!(fake.peak == 3, "3 jobs with a limit of 10 should all run at once, but at most {} did", fake.peak);
    assert!(run(0, 5).0.is_empty(), "0 jobs should give no results");
}
