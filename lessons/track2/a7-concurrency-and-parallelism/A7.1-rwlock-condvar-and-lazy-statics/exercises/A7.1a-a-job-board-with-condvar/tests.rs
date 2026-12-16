//! Hidden tests for exercise A7.1a, "A job board with Condvar".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

use std::sync::{Arc, mpsc};
use std::time::Duration;

// run() on a thread of its own, so workers that never stop fail the test instead of hanging it.
fn run_or_give_up(workers: usize, jobs: &'static [&'static str]) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(run(workers, jobs));
    });
    let mut done = rx.recv_timeout(Duration::from_secs(4)).unwrap_or_else(|_| {
        panic!("run({workers}, {jobs:?}) panicked or was still running after 4 seconds: does every worker get a \"stop\" of its own?")
    });
    done.sort();
    done
}

/// Oldest job first
#[test]
fn case_01() {
    let board = Board::new();
    board.post("first");
    board.post("second");
    assert_eq!(board.take(), "first", "the first take() after posting \"first\" and \"second\"");
    assert_eq!(board.take(), "second", "the second take()");
}

/// Waits for a job
#[test]
fn case_02() {
    let board = Arc::new(Board::new());
    let (tx, rx) = mpsc::channel();
    let worker = Arc::clone(&board);
    thread::spawn(move || {
        let _ = tx.send(worker.take());
    });
    thread::sleep(Duration::from_millis(100));
    // Wake the worker without posting anything, as the system is allowed to do.
    board.posted.notify_all();
    thread::sleep(Duration::from_millis(100));
    assert!(rx.try_recv() == Err(mpsc::TryRecvError::Empty), "take() on an empty board should still be waiting after a wake-up with no job, but it returned or panicked");
    board.post("late");
    let got = rx.recv_timeout(Duration::from_secs(4));
    assert_eq!(got, Ok("late".to_string()), "a waiting take() after post(\"late\")");
}

/// Two workers, five jobs
#[test]
fn case_03() {
    let done = run_or_give_up(2, &["job 1", "job 2", "job 3", "job 4", "job 5"]);
    assert_eq!(done, ["job 1", "job 2", "job 3", "job 4", "job 5"], "the jobs run(2, five jobs) returned, sorted");
}

/// No jobs, and more workers than jobs
#[test]
fn case_04() {
    assert_eq!(run_or_give_up(3, &[]), Vec::<String>::new(), "run(3, no jobs)");
    assert_eq!(run_or_give_up(4, &["only"]), ["only"], "run(4, one job)");
}

/// Waits on the Condvar
// forbid: [["\\A(?![\\s\\S]*\\bwait(_while|_timeout|_timeout_while)?\\s*\\()", "take() should wait on the Condvar (self.posted.wait), not check the queue over and over"]]
