//! Hidden tests for exercise 14.2a, "Flatten the public API".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Mixing two colours
#[test]
fn case_01() {
    assert_eq!(mix(PrimaryColor::Red, PrimaryColor::Yellow), "orange", "mix(Red, Yellow)");
    assert_eq!(mix(PrimaryColor::Yellow, PrimaryColor::Blue), "green", "mix(Yellow, Blue)");
    assert_eq!(mix(PrimaryColor::Red, PrimaryColor::Blue), "purple", "mix(Red, Blue)");
}

/// Either order
#[test]
fn case_02() {
    assert_eq!(mix(PrimaryColor::Yellow, PrimaryColor::Red), "orange", "mix(Yellow, Red)");
    assert_eq!(mix(PrimaryColor::Blue, PrimaryColor::Yellow), "green", "mix(Blue, Yellow)");
    assert_eq!(mix(PrimaryColor::Blue, PrimaryColor::Red), "purple", "mix(Blue, Red)");
}

/// The same colour
#[test]
fn case_03() {
    for c in [PrimaryColor::Red, PrimaryColor::Yellow, PrimaryColor::Blue] {
        assert_eq!(mix(c, c), "the same colour", "mix({c:?}, {c:?})");
    }
}

/// Re-exported at the top
#[test]
fn case_04() {
    let short: crate::PrimaryColor = crate::kinds::PrimaryColor::Red;
    assert_eq!(
        crate::mix(short, crate::PrimaryColor::Blue),
        crate::utils::mix(short, crate::kinds::PrimaryColor::Blue),
        "crate::mix and crate::utils::mix should be the same function"
    );
}
