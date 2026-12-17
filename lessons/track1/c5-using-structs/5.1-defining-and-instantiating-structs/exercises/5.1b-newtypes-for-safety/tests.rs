//! Hidden tests for exercise 5.1b, "Newtypes for safety".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Metres to feet
#[test]
fn case_01() {
    for (metres, feet) in [(1.0, 3.28084), (100.0, 328.084), (0.0, 0.0)] {
        let Feet(got) = to_feet(Meters(metres));
        assert!((got - feet).abs() < 0.005 * feet + 1e-9, "{metres} m is about {feet} ft, but to_feet gave {got}");
    }
}
