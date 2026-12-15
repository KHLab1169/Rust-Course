//! Hidden tests for exercise 15.3a, "Shared configuration".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn config() -> Rc<Config> {
    Rc::new(Config { server: String::from("api.example.com") })
}

/// Three workers
#[test]
fn case_01() {
    let cfg = config();
    let workers = make_workers(&cfg, 3);
    let ids: Vec<u32> = workers.iter().map(|w| w.id).collect();
    assert_eq!(ids, vec![1, 2, 3], "the ids from make_workers(&cfg, 3)");
    assert_eq!(Rc::strong_count(&cfg), 4, "the strong count with cfg and three workers");
}

/// One Config, shared
#[test]
fn case_02() {
    let cfg = config();
    let workers = make_workers(&cfg, 3);
    for w in &workers {
        assert!(Rc::ptr_eq(&w.config, &cfg), "worker {} should share cfg's Config, not hold a copy", w.id);
    }
}

/// Dropping workers
#[test]
fn case_03() {
    let cfg = config();
    let mut workers = make_workers(&cfg, 3);
    drop(workers.remove(0));
    assert_eq!(Rc::strong_count(&cfg), 3, "the strong count after dropping one worker");
    drop(workers);
    assert_eq!(Rc::strong_count(&cfg), 1, "the strong count after dropping every worker");
}

/// No workers
#[test]
fn case_04() {
    let cfg = config();
    assert!(make_workers(&cfg, 0).is_empty(), "make_workers(&cfg, 0) should be empty");
    assert_eq!(Rc::strong_count(&cfg), 1, "the strong count with no workers");
}
