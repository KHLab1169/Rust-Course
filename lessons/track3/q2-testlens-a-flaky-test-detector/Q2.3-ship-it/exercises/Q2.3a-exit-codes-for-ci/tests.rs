//! Hidden tests for exercise Q2.3a, "Exit codes for CI".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn t(id: &str, class: Class) -> TestStats {
    TestStats { id: id.into(), class }
}

/// All stable
#[test]
fn case_01() {
    let none = HashSet::new();
    assert_eq!(exit_code(&[t("a", Class::Stable)], &none, true), 0, "one stable test");
    assert_eq!(exit_code(&[], &none, true), 0, "no tests");
}

/// Flaky
#[test]
fn case_02() {
    let none = HashSet::new();
    assert_eq!(exit_code(&[t("a", Class::Flaky)], &none, true), 1, "a flaky test, fail_on_flaky");
    assert_eq!(exit_code(&[t("a", Class::Flaky)], &none, false), 0, "a flaky test, without fail_on_flaky");
}

/// The allow-list
#[test]
fn case_03() {
    let allow: HashSet<String> = ["a".to_string()].into();
    assert_eq!(exit_code(&[t("a", Class::Flaky)], &allow, true), 0, "an allowed flaky test");
    assert_eq!(exit_code(&[t("a", Class::Flaky), t("b", Class::Flaky)], &allow, true), 1, "one allowed flaky test and one new one");
}

/// Broken comes first
#[test]
fn case_04() {
    let allow: HashSet<String> = ["a".to_string()].into();
    assert_eq!(exit_code(&[t("a", Class::Flaky), t("b", Class::Broken)], &allow, true), 3, "a broken test");
    assert_eq!(exit_code(&[t("b", Class::Broken)], &HashSet::new(), false), 3, "a broken test without fail_on_flaky");
}
