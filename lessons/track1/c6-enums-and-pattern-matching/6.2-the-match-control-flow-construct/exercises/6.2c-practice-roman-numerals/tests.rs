//! Hidden tests for exercise 6.2c, "Practice: Roman numerals".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Single characters
#[test]
fn case_01() {
    assert_eq!(roman_value('X'), Some(10));
    assert_eq!(roman_value('M'), Some(1000));
    assert_eq!(roman_value('Z'), None);
}

/// Adding
#[test]
fn case_02() {
    assert_eq!(roman_to_int("XLII"), Some(42), "roman_to_int(\"XLII\")");
    assert_eq!(roman_to_int("III"), Some(3), "roman_to_int(\"III\")");
}

/// Subtracting
#[test]
fn case_03() {
    assert_eq!(roman_to_int("MCMXCIV"), Some(1994), "roman_to_int(\"MCMXCIV\")");
    assert_eq!(roman_to_int("IV"), Some(4), "roman_to_int(\"IV\")");
}

/// Invalid input
#[test]
fn case_04() {
    assert_eq!(roman_to_int("ABC"), None, "roman_to_int(\"ABC\")");
    assert_eq!(roman_to_int(""), None, "roman_to_int(\"\")");
    assert_eq!(roman_to_int("xii"), None, "roman_to_int(\"xii\")");
}
