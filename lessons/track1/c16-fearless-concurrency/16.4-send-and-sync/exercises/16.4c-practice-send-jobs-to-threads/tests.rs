//! Hidden tests for exercise 16.4c, "Practice: Send jobs to threads".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Results in order
#[test]
fn case_01() {
    let jobs: Vec<Job> = vec![Box::new(|| 1), Box::new(|| { std::thread::sleep(std::time::Duration::from_millis(30)); 2 }), Box::new(|| 3)];
    assert_eq!(run_jobs(jobs), vec![Some(1), Some(2), Some(3)]);
}

/// A panicking job
#[test]
fn case_02() {
    let jobs: Vec<Job> = vec![Box::new(|| 1), Box::new(|| panic!("job failed")), Box::new(|| 3)];
    assert_eq!(run_jobs(jobs), vec![Some(1), None, Some(3)]);
}

/// Runs in parallel
#[test]
fn case_03() {
    let start = std::time::Instant::now();
    let jobs: Vec<Job> = (0..4).map(|i| Box::new(move || { std::thread::sleep(std::time::Duration::from_millis(150)); i }) as Job).collect();
    assert_eq!(run_jobs(jobs), vec![Some(0), Some(1), Some(2), Some(3)]);
    assert!(start.elapsed().as_millis() < 450, "4 jobs of 150 ms took {} ms: start them all before joining", start.elapsed().as_millis());
}

/// Empty
#[test]
fn case_04() {
    assert!(run_jobs(Vec::new()).is_empty());
}
