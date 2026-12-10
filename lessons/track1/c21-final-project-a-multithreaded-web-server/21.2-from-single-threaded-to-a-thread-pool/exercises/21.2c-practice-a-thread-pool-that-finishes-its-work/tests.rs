//! Hidden tests for exercise 21.2c, "Practice: A thread pool that finishes its work".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Runs every job
#[test]
fn case_01() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let counter = Arc::new(AtomicUsize::new(0));
    {
        let pool = ThreadPool::new(4);
        assert_eq!(pool.size(), 4);
        for _ in 0..100 {
            let c = Arc::clone(&counter);
            pool.execute(move || { c.fetch_add(1, Ordering::SeqCst); });
        }
    }
    assert_eq!(counter.load(Ordering::SeqCst), 100, "every job must have run once the pool is dropped");
}

/// Uses several threads
#[test]
fn case_02() {
    use std::collections::HashSet;
    let ids = Arc::new(Mutex::new(HashSet::new()));
    {
        let pool = ThreadPool::new(3);
        for _ in 0..12 {
            let ids = Arc::clone(&ids);
            pool.execute(move || {
                std::thread::sleep(std::time::Duration::from_millis(20));
                ids.lock().unwrap().insert(std::thread::current().id());
            });
        }
    }
    assert!(ids.lock().unwrap().len() > 1, "jobs should run on more than one worker");
}

/// Size zero panics
#[test]
#[should_panic(expected = "size must be at least 1")]
fn case_03() {
    ThreadPool::new(0);
}
