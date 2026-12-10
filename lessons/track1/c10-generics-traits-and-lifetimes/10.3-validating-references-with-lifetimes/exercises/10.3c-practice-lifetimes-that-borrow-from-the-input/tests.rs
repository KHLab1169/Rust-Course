//! Hidden tests for exercise 10.3c, "Practice: Lifetimes that borrow from the input".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Longest line
#[test]
fn case_01() {
    assert_eq!(longest_line("tea\nbiscuits\njam", "-"), "biscuits");
    assert_eq!(longest_line("ab\ncd", "-"), "ab");
    assert_eq!(longest_line("", "none"), "none");
    assert_eq!(longest_line("\n\n", "none"), "none");
}

/// Words
#[test]
fn case_02() {
    let mut w = Words::new("  a bb  ccc ");
    assert_eq!(w.next_word(), Some("a"));
    assert_eq!(w.next_word(), Some("bb"));
    assert_eq!(w.next_word(), Some("ccc"));
    assert_eq!(w.next_word(), None);
    assert_eq!(w.next_word(), None);
}

/// Words outlive the splitter
#[test]
fn case_03() {
    let text = String::from("one two");
    let first;
    {
        let mut w = Words::new(&text);
        first = w.next_word();
    }
    assert_eq!(first, Some("one"));
}
