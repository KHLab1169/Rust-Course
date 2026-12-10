//! Hidden tests for exercise A15.4a, "Configuration from the environment".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Defaults
#[test]
fn case_01() {
    let env = HashMap::from([("DATABASE_URL".to_string(), "postgres://db/app".to_string())]);
    assert_eq!(Config::from_env(&env), Ok(Config { database_url: "postgres://db/app".to_string(), port: 8000, debug: false, workers: 2 }));
}

/// Values are converted
#[test]
fn case_02() {
    let env: HashMap<String, String> = [("DATABASE_URL", " sqlite://x.db "), ("PORT", "9090"), ("DEBUG", "Yes"), ("WORKERS", "8"), ("HOME", "/root")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    assert_eq!(Config::from_env(&env), Ok(Config { database_url: "sqlite://x.db".to_string(), port: 9090, debug: true, workers: 8 }));
}

/// Words for true and false
#[test]
fn case_03() {
    for (word, want) in [("1", true), ("TRUE", true), ("on", true), ("0", false), ("No", false), ("off", false)] {
        let env = HashMap::from([("DATABASE_URL".to_string(), "x".to_string()), ("DEBUG".to_string(), word.to_string())]);
        assert_eq!(Config::from_env(&env).unwrap().debug, want, "DEBUG={word}");
    }
}

/// Every problem is reported at once
#[test]
fn case_04() {
    let env: HashMap<String, String> = [("PORT", "http"), ("DEBUG", "maybe"), ("WORKERS", "0")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    assert_eq!(Config::from_env(&env), Err(vec![
        "DATABASE_URL is required".to_string(),
        "PORT must be a whole number, got \"http\"".to_string(),
        "WORKERS must be between 1 and 64, got 0".to_string(),
        "DEBUG must be true or false, got \"maybe\"".to_string(),
    ]));
}

/// Ranges and blank values
#[test]
fn case_05() {
    let mk = |pairs: &[(&str, &str)]| -> HashMap<String, String> { pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() };
    assert_eq!(Config::from_env(&mk(&[("DATABASE_URL", "x"), ("PORT", "70000")])), Err(vec!["PORT must be between 1 and 65535, got 70000".to_string()]));
    assert_eq!(Config::from_env(&mk(&[("DATABASE_URL", "   ")])), Err(vec!["DATABASE_URL is required".to_string()]));
    assert_eq!(Config::from_env(&mk(&[("DATABASE_URL", "x"), ("WORKERS", "65")])), Err(vec!["WORKERS must be between 1 and 64, got 65".to_string()]));
    let top = Config::from_env(&mk(&[("DATABASE_URL", "x"), ("PORT", "65535"), ("WORKERS", "64")])).unwrap();
    assert_eq!((top.port, top.workers), (65535, 64), "the top of each range is allowed");
}
