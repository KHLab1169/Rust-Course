//! Hidden tests for exercise W1.3a, "Configuration and graceful shutdown".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn with(settings: &[(&str, &str)]) -> Config {
    let settings: Vec<(String, String)> = settings.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect();
    config_from(move |name| settings.iter().find(|(known, _)| known == name).map(|(_, value)| value.clone()))
}

/// The defaults
#[test]
fn case_01() {
    let config = with(&[]);
    assert_eq!(config.addr, "127.0.0.1:3000", "addr when TASKHUB_ADDR isn't set");
    assert_eq!(config.db_path, "taskhub.db", "db_path when TASKHUB_DB isn't set");
}

/// Both variables set
#[test]
fn case_02() {
    let config = with(&[("TASKHUB_ADDR", "0.0.0.0:8080"), ("TASKHUB_DB", "/var/lib/taskhub/tasks.db")]);
    assert_eq!(config.addr, "0.0.0.0:8080", "addr when TASKHUB_ADDR is 0.0.0.0:8080");
    assert_eq!(config.db_path, "/var/lib/taskhub/tasks.db", "db_path when TASKHUB_DB is /var/lib/taskhub/tasks.db");
}

/// Only the address set
#[test]
fn case_03() {
    let config = with(&[("TASKHUB_ADDR", "127.0.0.1:4000")]);
    assert_eq!(config.addr, "127.0.0.1:4000", "addr when TASKHUB_ADDR is 127.0.0.1:4000");
    assert_eq!(config.db_path, "taskhub.db", "db_path keeps its default when only TASKHUB_ADDR is set");
}

/// Only the database path set
#[test]
fn case_04() {
    let config = with(&[("TASKHUB_DB", "test.db")]);
    assert_eq!(config.addr, "127.0.0.1:3000", "addr keeps its default when only TASKHUB_DB is set");
    assert_eq!(config.db_path, "test.db", "db_path when TASKHUB_DB is test.db");
}

/// Other variables are ignored
#[test]
fn case_05() {
    let config = with(&[("ADDR", "10.0.0.1:1"), ("DB", "other.db"), ("PATH", "/usr/bin")]);
    assert_eq!(config, Config { addr: "127.0.0.1:3000".into(), db_path: "taskhub.db".into() }, "only TASKHUB_ADDR and TASKHUB_DB are read");
}
