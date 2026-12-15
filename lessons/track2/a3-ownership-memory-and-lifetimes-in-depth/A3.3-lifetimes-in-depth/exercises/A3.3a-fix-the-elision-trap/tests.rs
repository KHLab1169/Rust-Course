//! Hidden tests for exercise A3.3a, "Fix the elision trap".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Outlives the Config
#[test]
fn case_01() {
    let text = String::from("host = localhost\nport = 8080");
    let port;
    {
        let cfg = Config { raw: &text };
        port = cfg.get("port");
    }
    assert_eq!(port, Some("8080"), "get(\"port\"), used after the Config is dropped");
}

/// Values are trimmed
#[test]
fn case_02() {
    let cfg = Config { raw: "  host =   localhost  \nname=noor" };
    assert_eq!(cfg.get("host"), Some("localhost"), "get(\"host\")");
    assert_eq!(cfg.get("name"), Some("noor"), "get(\"name\")");
}

/// Missing keys
#[test]
fn case_03() {
    let cfg = Config { raw: "port = 8080\njust a comment" };
    assert_eq!(cfg.get("missing"), None, "get(\"missing\")");
    assert_eq!(cfg.get("po"), None, "get(\"po\"): keys must match exactly");
}
