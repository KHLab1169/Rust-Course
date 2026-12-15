//! Hidden tests for exercise 21.3b, "A fallible pool builder".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Zero is an error
#[test]
fn case_01() {
    let err = ThreadPool::build(0).err().expect("ThreadPool::build(0) should be an Err");
    assert_eq!(err.to_string(), "cannot create thread pool: size must be at least 1", "the error from build(0), displayed");
}

/// A standard error
#[test]
fn case_02() {
    fn make(size: usize) -> Result<ThreadPool, Box<dyn std::error::Error>> {
        Ok(ThreadPool::build(size)?)
    }
    assert!(make(0).is_err(), "? on build(0) inside a function returning Box<dyn Error>");
    assert!(make(1).is_ok(), "? on build(1) inside a function returning Box<dyn Error>");
}

/// The pool runs jobs
#[test]
fn case_03() {
    let pool = ThreadPool::build(2).expect("ThreadPool::build(2) should be Ok");
    let (tx, rx) = mpsc::channel();
    for i in 0..4 {
        let tx = tx.clone();
        pool.execute(move || tx.send(i).unwrap());
    }
    drop(tx);
    let mut got: Vec<i32> = rx.iter().take(4).collect();
    got.sort();
    assert_eq!(got, vec![0, 1, 2, 3], "results of 4 jobs on a pool of 2");
}
