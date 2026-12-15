//! Hidden tests for exercise A5.2a, "TryFrom for a validated type".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// From numbers
#[test]
fn case_01() {
    assert_eq!(Weekday::try_from(1), Ok(Weekday::Mon), "Weekday::try_from(1)");
    assert_eq!(Weekday::try_from(5), Ok(Weekday::Fri), "Weekday::try_from(5)");
    assert_eq!(Weekday::try_from(7), Ok(Weekday::Sun), "Weekday::try_from(7)");
}

/// Round trips
#[test]
fn case_02() {
    for n in 1..=7u8 {
        let d = Weekday::try_from(n).unwrap_or_else(|e| panic!("Weekday::try_from({n}) failed: {e}"));
        assert_eq!(u8::from(d), n, "u8::from(Weekday::try_from({n}))");
    }
}

/// Invalid numbers
#[test]
fn case_03() {
    assert_eq!(Weekday::try_from(9), Err("9 is not a weekday number (1-7)".to_string()), "Weekday::try_from(9)");
    assert_eq!(Weekday::try_from(0), Err("0 is not a weekday number (1-7)".to_string()), "Weekday::try_from(0)");
}

/// try_into
#[test]
fn case_04() {
    let d: Result<Weekday, String> = 6u8.try_into();
    assert_eq!(d, Ok(Weekday::Sat), "6u8.try_into()");
}
