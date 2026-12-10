//! Hidden tests for exercise 8.2c, "Practice: Acronyms and safe truncation".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Acronym
#[test]
fn case_01() {
    assert_eq!(acronym("Portable Network Graphics"), "PNG");
    assert_eq!(acronym("as soon as possible"), "ASAP");
}

/// Hyphens and punctuation
#[test]
fn case_02() {
    assert_eq!(acronym("Complementary metal-oxide semiconductor"), "CMOS");
    assert_eq!(acronym("Hello, (big) world"), "HBW");
    assert_eq!(acronym(""), "");
}

/// Truncate by characters
#[test]
fn case_03() {
    assert_eq!(truncate_chars("héllo wörld", 5), "héllo…", "truncate_chars(\"héllo wörld\", 5)");
}

/// Short enough
#[test]
fn case_04() {
    assert_eq!(truncate_chars("tea", 5), "tea");
    assert_eq!(truncate_chars("tea", 3), "tea");
    assert_eq!(truncate_chars("héllo", 5), "héllo", "5 characters (but 6 bytes) fit in 5");
}
