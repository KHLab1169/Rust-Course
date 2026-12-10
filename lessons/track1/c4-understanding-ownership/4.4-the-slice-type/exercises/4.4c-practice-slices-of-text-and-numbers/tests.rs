//! Hidden tests for exercise 4.4c, "Practice: Slices of text and numbers".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// First sentence
#[test]
fn case_01() {
    assert_eq!(first_sentence("Hi there. How are you?"), "Hi there.", "first_sentence(\"Hi there. How are you?\")");
    assert_eq!(first_sentence("Stop! Now."), "Stop!", "first_sentence(\"Stop! Now.\")");
}

/// No ending
#[test]
fn case_02() {
    assert_eq!(first_sentence("  no ending "), "no ending", "first_sentence(\"  no ending \")");
}

/// It borrows
#[test]
fn case_03() {
    let text = String::from(" A. B.");
    let s = first_sentence(&text);
    assert!(text.as_ptr() as usize <= s.as_ptr() as usize, "Return a slice of the input, not a new String");
    assert_eq!(s, "A.");
}

/// Middle
#[test]
fn case_04() {
    assert_eq!(middle(&[1, 2, 3, 4]), &[2, 3], "middle(&[1, 2, 3, 4])");
    assert_eq!(middle(&[1, 2, 3]), &[2], "middle(&[1, 2, 3])");
}

/// Too short
#[test]
fn case_05() {
    assert!(middle(&[1, 2]).is_empty(), "middle(&[1, 2]) should be empty");
    assert!(middle(&[]).is_empty());
}
