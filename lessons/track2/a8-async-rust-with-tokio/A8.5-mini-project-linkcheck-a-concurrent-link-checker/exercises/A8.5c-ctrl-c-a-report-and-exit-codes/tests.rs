//! Hidden tests for exercise A8.5c, "Ctrl+C, a report and exit codes".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

use std::cell::{Cell, RefCell};

fn block_on<F: std::future::Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

// Runs the worker with a stop that comes during check number stop_during (counted from 1; 0 is before the start).
// Returns the outcomes and the URLs that were checked.
fn run(urls: &[&str], stop_during: Option<usize>) -> (Vec<Outcome>, Vec<String>) {
    let stop = Cell::new(stop_during == Some(0));
    let checked = RefCell::new(Vec::new());
    let urls: Vec<String> = urls.iter().map(|url| url.to_string()).collect();
    let check = async |url: &str| {
        checked.borrow_mut().push(url.to_string());
        if stop_during == Some(checked.borrow().len()) {
            stop.set(true);
        }
        !url.contains("broken")
    };
    let out = block_on(work(urls.into_iter(), || stop.get(), check));
    (out, checked.into_inner())
}

fn checked(url: &str, ok: bool) -> Outcome {
    Outcome::Checked { url: url.to_string(), ok }
}

fn skipped(url: &str) -> Outcome {
    Outcome::Skipped(url.to_string())
}

/// Without a stop
#[test]
fn case_01() {
    let (out, _) = run(&["a", "broken", "c"], None);
    assert_eq!(out, [checked("a", true), checked("broken", false), checked("c", true)], "three URLs and no stop");
    assert!(run(&[], None).0.is_empty(), "no URLs should give no outcomes");
}

/// A stop during a check
#[test]
fn case_02() {
    let (out, seen) = run(&["a", "broken", "c", "d"], Some(2));
    assert_eq!(out, [checked("a", true), checked("broken", false), skipped("c"), skipped("d")], "four URLs, with a stop during the second check");
    assert_eq!(seen, ["a", "broken"], "the URLs that were checked: nothing should start after the stop");
}

/// A stop before the start
#[test]
fn case_03() {
    let (out, seen) = run(&["a", "b"], Some(0));
    assert_eq!(out, [skipped("a"), skipped("b")], "two URLs, with a stop before the first");
    assert!(seen.is_empty(), "nothing should be checked after the stop, but these were: {seen:?}");
}

/// Exit codes
#[test]
fn case_04() {
    for (broken, skipped, code) in [(0, 0, 0), (3, 0, 1), (0, 1, 2), (3, 2, 2)] {
        assert_eq!(exit_code(broken, skipped), code, "exit_code({broken}, {skipped})");
    }
}
