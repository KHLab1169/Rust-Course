//! Hidden tests for exercise A7.1b, "Read-mostly configuration".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn config(level: &str) -> Arc<RwLock<Config>> {
    Arc::new(RwLock::new(Config { log_level: level.to_string() }))
}

/// Changes the level
#[test]
fn case_01() {
    let cfg = config("info");
    set_level(&cfg, "debug");
    assert_eq!(cfg.read().unwrap().log_level, "debug", "log_level after set_level(&cfg, \"debug\")");
}

/// The lock is free while showing
#[test]
fn case_02() {
    let cfg = config("info");
    let mut calls = 0;
    read_levels(&cfg, 2, |_| {
        calls += 1;
        assert!(cfg.try_write().is_ok(), "the lock is still held while show runs: let go of the read guard first");
    });
    assert_eq!(calls, 2, "how many times read_levels(&cfg, 2, show) called show");
    read_levels(&cfg, 0, |_| panic!("read_levels(&cfg, 0, show) should never call show"));
}

/// Sees a change
#[test]
fn case_03() {
    let cfg = config("info");
    let mut seen = Vec::new();
    read_levels(&cfg, 4, |level| {
        seen.push(level.to_string());
        if seen.len() == 2 {
            let Ok(mut config) = cfg.try_write() else {
                panic!("the lock is still held while show runs: let go of the read guard first");
            };
            config.log_level = "debug".to_string();
        }
    });
    assert_eq!(seen, ["info", "info", "debug", "debug"], "the levels shown when the level changes after the second one");
}

/// Three readers
#[test]
fn case_04() {
    let cfg = config("warn");
    let handles = start_readers(&cfg, 3, 2);
    assert_eq!(handles.len(), 3, "the number of handles from start_readers(&cfg, 3, 2)");
    for handle in handles {
        assert_eq!(handle.join().unwrap(), ["warn", "warn"], "the levels one reader saw");
    }
}

/// Readers and a writer together
#[test]
fn case_05() {
    let cfg = config("info");
    let handles = start_readers(&cfg, 3, 6);
    thread::sleep(Duration::from_millis(25));
    cfg.write().unwrap().log_level = "debug".to_string();
    for handle in handles {
        let seen = handle.join().unwrap();
        assert_eq!(seen.len(), 6, "how many levels one reader saw with times = 6");
        let old = seen.iter().take_while(|level| *level == "info").count();
        assert!(seen[old..].iter().all(|level| level == "debug"), "a reader should see \"info\" first and only \"debug\" after the change, but saw {seen:?}");
    }
}
