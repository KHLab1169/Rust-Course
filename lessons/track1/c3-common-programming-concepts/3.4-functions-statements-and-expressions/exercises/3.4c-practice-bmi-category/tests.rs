//! Hidden tests for exercise 3.4c, "Practice: BMI category".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// BMI value
#[test]
fn case_01() {
    let v = bmi(70.0, 1.75);
    assert!((v - 22.857).abs() < 0.01, "bmi(70.0, 1.75) should be about 22.86, got {v}");
}

/// Categories
#[test]
fn case_02() {
    assert_eq!(bmi_category(50.0, 1.75), "underweight", "bmi_category(50.0, 1.75)");
    assert_eq!(bmi_category(70.0, 1.75), "normal", "bmi_category(70.0, 1.75)");
    assert_eq!(bmi_category(85.0, 1.75), "overweight", "bmi_category(85.0, 1.75)");
    assert_eq!(bmi_category(100.0, 1.75), "obese", "bmi_category(100.0, 1.75)");
}

/// Exactly 25 is overweight
#[test]
fn case_03() {
    assert_eq!(bmi_category(25.0, 1.0), "overweight", "bmi_category(25.0, 1.0) has BMI 25.0");
    assert_eq!(bmi_category(18.5, 1.0), "normal", "bmi_category(18.5, 1.0) has BMI 18.5");
}
