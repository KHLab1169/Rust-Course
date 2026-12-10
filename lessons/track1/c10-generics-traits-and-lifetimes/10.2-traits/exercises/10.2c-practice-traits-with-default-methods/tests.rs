//! Hidden tests for exercise 10.2c, "Practice: Traits with default methods".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Circle
#[test]
fn case_01() {
    assert_eq!(Circle { radius: 1.0 }.describe(), "circle with area 3.14");
}

/// Square
#[test]
fn case_02() {
    assert_eq!(Square { side: 2.0 }.describe(), "square with area 4.00");
}

/// Total area
#[test]
fn case_03() {
    let c = Circle { radius: 1.0 };
    let s = Square { side: 3.0 };
    let t = total_area(&c, &s);
    assert!((t - (std::f64::consts::PI + 9.0)).abs() < 1e-9, "total_area gave {t}");
    assert_eq!(total_area(&s, &s), 18.0);
}
