//! Hidden tests for exercise A1.2a, "Run-length encoding".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Runs
#[test]
fn case_01() {
    assert_eq!(rle("aaabccdddd"), "a3b1c2d4", "rle(\"aaabccdddd\")");
    assert_eq!(rle("abc"), "a1b1c1", "rle(\"abc\")");
}

/// Empty and single
#[test]
fn case_02() {
    assert_eq!(rle(""), "", "rle(\"\")");
    assert_eq!(rle("z"), "z1", "rle(\"z\")");
}

/// Long runs and repeats
#[test]
fn case_03() {
    assert_eq!(rle("aaaaaaaaaaaa"), "a12", "rle of twelve a's");
    assert_eq!(rle("aabaa"), "a2b1a2", "rle(\"aabaa\"): a character can start a new run later");
}

/// Characters, not bytes
#[test]
fn case_04() {
    assert_eq!(rle("éééx"), "é3x1", "rle(\"éééx\")");
}
