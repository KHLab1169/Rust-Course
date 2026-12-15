//! Hidden tests for exercise 18.2a, "A plugin pipeline".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Trim, replace, upper
#[test]
fn case_01() {
    let steps: Vec<Box<dyn Step>> = vec![
        Box::new(Trim),
        Box::new(Replace { from: "rust".into(), to: "Rust".into() }),
        Box::new(Upper),
    ];
    assert_eq!(run(&steps, "  i like rust  "), "I LIKE RUST", "Trim, Replace(rust -> Rust), Upper on \"  i like rust  \"");
}

/// Order matters
#[test]
fn case_02() {
    let steps: Vec<Box<dyn Step>> = vec![Box::new(Upper), Box::new(Replace { from: "A".into(), to: "4".into() })];
    assert_eq!(run(&steps, "banana"), "B4N4N4", "Upper, then Replace(A -> 4) on \"banana\"");
}

/// Trim on its own
#[test]
fn case_03() {
    let steps: Vec<Box<dyn Step>> = vec![Box::new(Trim)];
    assert_eq!(run(&steps, "  hi  "), "hi", "Trim on \"  hi  \"");
}

/// No steps
#[test]
fn case_04() {
    assert_eq!(run(&[], "as it was"), "as it was", "run with no steps");
}

/// A step of your own
#[test]
fn case_05() {
    struct Exclaim;
    impl Step for Exclaim {
        fn name(&self) -> &str {
            "exclaim"
        }
        fn apply(&self, s: String) -> String {
            s + "!"
        }
    }
    let steps: Vec<Box<dyn Step>> = vec![Box::new(Upper), Box::new(Exclaim)];
    assert_eq!(run(&steps, "hey"), "HEY!", "Upper, then a new Exclaim step, on \"hey\"");
}
