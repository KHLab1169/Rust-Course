//! Hidden tests for exercise 11.2c, "Practice: Results in tests and precise panics".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Valid ports
#[test]
fn case_01() {
    fn check() -> Result<(), String> {
        assert_eq!(parse_port(" 8080 ")?, 8080);
        assert_eq!(parse_port("1")?, 1);
        assert_eq!(parse_port("65535")?, 65535);
        Ok(())
    }
    check().unwrap();
}

/// Not a number
#[test]
fn case_02() {
    assert_eq!(parse_port(" http "), Err("not a number: http".to_string()));
}

/// Out of range
#[test]
fn case_03() {
    assert_eq!(parse_port("99999"), Err("port out of range: 99999".to_string()));
    assert_eq!(parse_port("0"), Err("port out of range: 0".to_string()));
}

/// Clamping
#[test]
fn case_04() {
    assert_eq!(clamp_volume(150), 100);
    assert_eq!(clamp_volume(42), 42);
    assert_eq!(clamp_volume(0), 0);
}

/// Negative volume panics
#[test]
#[should_panic(expected = "volume must not be negative")]
fn case_05() {
    clamp_volume(-1);
}
