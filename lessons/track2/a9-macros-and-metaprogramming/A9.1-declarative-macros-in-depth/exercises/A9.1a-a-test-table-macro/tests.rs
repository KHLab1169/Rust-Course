//! Hidden tests for exercise A9.1a, "A test-table macro".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Passing cases
#[test]
#[allow(unnameable_test_items)]
fn case_01() {
    {
        test_cases! {
            one_and_two: (1, 2) => 3,
            negative: (-5, 2) => -3,
        }
        one_and_two();
        negative();
    }
}

/// A wrong expectation fails
#[test]
#[allow(unnameable_test_items)]
fn case_02() {
    {
        test_cases! {
            right: (2, 2) => 4,
            wrong: (1, 1) => 3,
        }
        right();
        let failed = std::panic::catch_unwind(wrong).is_err();
        assert!(failed, "the test made from wrong: (1, 1) => 3 should fail");
    }
}
