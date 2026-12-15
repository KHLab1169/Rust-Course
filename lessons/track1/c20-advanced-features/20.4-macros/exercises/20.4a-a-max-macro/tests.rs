//! Hidden tests for exercise 20.4a, "A max! macro".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One value
#[test]
fn case_01() {
    assert_eq!(max!(3), 3, "max!(3)");
    assert_eq!(max!(-1), -1, "max!(-1)");
}

/// Several values
#[test]
fn case_02() {
    assert_eq!(max!(3, 9, 2), 9, "max!(3, 9, 2)");
    assert_eq!(max!(1, 5, 3, 4), 5, "max!(1, 5, 3, 4)");
    assert_eq!(max!(7, 2), 7, "max!(7, 2)");
}

/// Strings
#[test]
fn case_03() {
    assert_eq!(max!("pear", "apple"), "pear", "max!(\"pear\", \"apple\")");
}

/// Each expression runs once
#[test]
fn case_04() {
    let mut calls = 0;
    let mut next = |v: i32| {
        calls += 1;
        v
    };
    let m = max!(next(4), next(8), next(6));
    assert_eq!(m, 8, "max!(next(4), next(8), next(6))");
    assert_eq!(calls, 3, "calls to next: each expression should be evaluated once");
}
