//! Hidden tests for exercise 8.2a, "Pig Latin".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Starts with a consonant
#[test]
fn case_01() {
    assert_eq!(pig_latin("first"), "irst-fay", "pig_latin(\"first\")");
    assert_eq!(pig_latin("rust"), "ust-ray", "pig_latin(\"rust\")");
}

/// Starts with a vowel
#[test]
fn case_02() {
    assert_eq!(pig_latin("apple"), "apple-hay", "pig_latin(\"apple\")");
    assert_eq!(pig_latin("Apple"), "Apple-hay", "pig_latin(\"Apple\")");
}

/// A two-byte first letter
#[test]
fn case_03() {
    assert_eq!(pig_latin("élan"), "lan-éay", "pig_latin(\"élan\")");
}

/// Empty
#[test]
fn case_04() {
    assert_eq!(pig_latin(""), "", "pig_latin(\"\")");
}
