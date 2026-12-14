//! Hidden tests for exercise 4.3b, "Mutate through a reference".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn shouted(text: &str) -> String {
    let mut s = String::from(text);
    shout(&mut s);
    s
}

/// Upper case with !
#[test]
fn case_01() {
    assert_eq!(shouted("hello"), "HELLO!", "after shout(\"hello\")");
    assert_eq!(shouted("Hi there"), "HI THERE!", "after shout(\"Hi there\")");
}

/// Empty
#[test]
fn case_02() {
    assert_eq!(shouted(""), "!", "after shout(\"\")");
}
