//! Hidden tests for exercise Q1.2a, "The concurrency-limited runner".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

#[derive(Default)]
struct Counts {
    in_flight: usize,
    peak: usize,
    started: usize,
    gave_up: bool,
}

// A fake target that counts the hits in flight. A hit waits until `wanted` hits are in flight together;
// the first one that waits too long gives up for all of them, so a wrong answer costs one short wait.
struct Gate {
    counts: std::sync::Mutex<Counts>,
    changed: std::sync::Condvar,
    wanted: usize,
    patience: std::time::Duration,
}

impl Gate {
    fn new(wanted: usize, patience_ms: u64) -> Gate {
        Gate {
            counts: std::sync::Mutex::new(Counts::default()),
            changed: std::sync::Condvar::new(),
            wanted,
            patience: std::time::Duration::from_millis(patience_ms),
        }
    }

    fn peak(&self) -> usize {
        self.counts.lock().unwrap().peak
    }

    fn started(&self) -> usize {
        self.counts.lock().unwrap().started
    }
}

impl BlockingTarget for Gate {
    fn hit(&self) -> Outcome {
        let mut counts = self.counts.lock().unwrap();
        let number = counts.started;
        counts.started += 1;
        counts.in_flight += 1;
        counts.peak = counts.peak.max(counts.in_flight);
        self.changed.notify_all();
        let wanted = self.wanted;
        let (mut counts, waited) = self
            .changed
            .wait_timeout_while(counts, self.patience, |c| c.peak < wanted && !c.gave_up)
            .unwrap();
        if waited.timed_out() {
            counts.gave_up = true;
            self.changed.notify_all();
        }
        counts.in_flight -= 1;
        Outcome::Response { status: number as u16, latency: std::time::Duration::from_millis(1) }
    }
}

fn statuses(outcomes: &[Outcome]) -> Vec<u16> {
    let mut seen: Vec<u16> = outcomes
        .iter()
        .map(|outcome| match outcome {
            Outcome::Response { status, .. } => *status,
            Outcome::Error { .. } => u16::MAX,
        })
        .collect();
    seen.sort();
    seen
}

/// One outcome for every request
#[test]
fn case_01() {
    let target = Gate::new(1, 2000);
    let outcomes = run_blocking(&target, 50, 5);
    assert_eq!(outcomes.len(), 50, "run_blocking(&target, 50, 5) should return 50 outcomes");
    assert_eq!(target.started(), 50, "the target should be hit 50 times");
    assert_eq!(statuses(&outcomes), (0..50).collect::<Vec<u16>>(), "each outcome the target returned should be in the result once");
}

/// The workers run at the same time
#[test]
fn case_02() {
    // each hit waits for 4 to be in flight together; one request at a time never gets there
    let target = Gate::new(4, 2000);
    let outcomes = run_blocking(&target, 12, 4);
    assert_eq!(outcomes.len(), 12, "run_blocking(&target, 12, 4) should return 12 outcomes");
    assert_eq!(target.peak(), 4, "with a concurrency of 4, 4 hits should be in flight together (the most seen was {})", target.peak());
}

/// Never more than the limit in flight
#[test]
fn case_03() {
    // the first hits wait a moment for a 4th one, which must not come
    let target = Gate::new(4, 1000);
    let outcomes = run_blocking(&target, 9, 3);
    assert_eq!(outcomes.len(), 9, "run_blocking(&target, 9, 3) should return 9 outcomes");
    assert!(target.peak() <= 3, "with a concurrency of 3, {} hits were in flight together", target.peak());
}

/// Fewer requests than workers
#[test]
fn case_04() {
    let target = Gate::new(1, 2000);
    let outcomes = run_blocking(&target, 3, 8);
    assert_eq!(target.started(), 3, "3 requests with 8 workers: the target should be hit 3 times");
    assert_eq!(outcomes.len(), 3, "3 requests with 8 workers should return 3 outcomes");
}

/// A concurrency of 0 counts as 1
#[test]
fn case_05() {
    let target = Gate::new(1, 2000);
    let outcomes = run_blocking(&target, 4, 0);
    assert_eq!(outcomes.len(), 4, "run_blocking(&target, 4, 0) should still send the 4 requests");
    assert_eq!(target.peak(), 1, "a concurrency of 0 should send one request at a time");
}

/// No requests
#[test]
fn case_06() {
    let target = Gate::new(1, 2000);
    let outcomes = run_blocking(&target, 0, 5);
    assert!(outcomes.is_empty(), "0 requests should give an empty Vec");
    assert_eq!(target.started(), 0, "0 requests: the target should not be hit");
}
