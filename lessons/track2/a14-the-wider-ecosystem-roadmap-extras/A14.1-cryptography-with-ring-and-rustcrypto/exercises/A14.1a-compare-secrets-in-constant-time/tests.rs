//! Hidden tests for exercise A14.1a, "Compare secrets in constant time".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Hex encoding
#[test]
fn case_01() {
    assert_eq!(to_hex(&[0, 15, 255]), "000fff");
    assert_eq!(to_hex(&[]), "");
}

/// Hex decoding
#[test]
fn case_02() {
    assert_eq!(from_hex("DEADbeef"), Some(vec![0xde, 0xad, 0xbe, 0xef]));
    assert_eq!(from_hex(&to_hex(&[1, 2, 250])), Some(vec![1, 2, 250]), "round trip");
}

/// Bad hex
#[test]
fn case_03() {
    assert_eq!(from_hex("abc"), None, "odd length");
    assert_eq!(from_hex("zz"), None);
    assert_eq!(from_hex("é1"), None);
}

/// Constant-time equality
#[test]
fn case_04() {
    assert!(constant_time_eq(b"token", b"token"));
    assert!(!constant_time_eq(b"token", b"tokem"));
    assert!(!constant_time_eq(b"token", b"tok"));
    assert!(constant_time_eq(b"", b""));
}

/// Looks at every byte
#[test]
fn case_05() {
    let src = include_str!("exercise.rs");
    let body = src.split("pub fn constant_time_eq").nth(1).unwrap_or("").split("mod grader_tests").next().unwrap_or("");
    assert!(body.contains('^') && body.contains('|'), "Combine the byte differences with ^ and |");
    assert!(!body.contains("== b[") && !body.contains("a == b"), "Don't compare the slices with ==: it can stop at the first difference");
}
