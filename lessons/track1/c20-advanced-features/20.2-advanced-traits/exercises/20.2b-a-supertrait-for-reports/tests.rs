//! Hidden tests for exercise 20.2b, "A supertrait for reports".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Display
#[test]
fn case_01() {
    assert_eq!(TestRun { passed: 47, failed: 3 }.to_string(), "47/50 passed (94%)", "47 passed and 3 failed, displayed");
    assert_eq!(TestRun { passed: 2, failed: 1 }.to_string(), "2/3 passed (67%)", "2 passed and 1 failed, displayed");
}

/// Report
#[test]
fn case_02() {
    assert_eq!(
        TestRun { passed: 47, failed: 3 }.report(),
        "47/50 passed (94%)\n  details: TestRun { passed: 47, failed: 3 }",
        "report() for 47 passed and 3 failed"
    );
}

/// Any Display + Debug type can report
#[test]
fn case_03() {
    #[derive(Debug)]
    struct Build(u8);
    impl fmt::Display for Build {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "build {}", self.0)
        }
    }
    impl Report for Build {}
    assert_eq!(Build(7).report(), "build 7\n  details: Build(7)", "report() on another type");
}
