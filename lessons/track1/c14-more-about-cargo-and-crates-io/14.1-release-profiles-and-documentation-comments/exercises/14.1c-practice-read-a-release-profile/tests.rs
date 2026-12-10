//! Hidden tests for exercise 14.1c, "Practice: Read a release profile".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Release section
#[test]
fn case_01() {
    let toml = "[package]\nname = \"app\"\n\n[profile.release]\nopt-level = 3\nlto = \"fat\"\n";
    let s = release_settings(toml);
    assert_eq!(s.get("opt-level").map(String::as_str), Some("3"));
    assert_eq!(s.get("lto").map(String::as_str), Some("fat"));
    assert_eq!(s.len(), 2, "Only the release keys: {s:?}");
}

/// Stops at the next section
#[test]
fn case_02() {
    let toml = "[profile.release]\npanic = \"abort\"\n[profile.dev]\nopt-level = 1\n";
    let s = release_settings(toml);
    assert_eq!(s.len(), 1, "got {s:?}");
    assert!(!s.contains_key("opt-level"));
}

/// Comments and missing section
#[test]
fn case_03() {
    let toml = "[profile.release]\n# fast builds\n\ndebug = true\n";
    assert_eq!(release_settings(toml).len(), 1);
    assert!(release_settings("[package]\nname = \"x\"").is_empty());
}
