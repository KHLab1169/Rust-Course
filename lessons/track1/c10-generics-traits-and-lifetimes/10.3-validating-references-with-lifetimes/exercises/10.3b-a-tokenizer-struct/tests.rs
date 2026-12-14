//! Hidden tests for exercise 10.3b, "A tokenizer struct".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Words between spaces
#[test]
fn case_01() {
    let mut w = Words { text: "  borrow  checker rules " };
    assert_eq!(w.next_word(), Some("borrow"), "the first word");
    assert_eq!(w.next_word(), Some("checker"), "the second word");
    assert_eq!(w.next_word(), Some("rules"), "the third word");
    assert_eq!(w.next_word(), None, "after the last word");
}

/// One word
#[test]
fn case_02() {
    let mut w = Words { text: "one" };
    assert_eq!(w.next_word(), Some("one"), "the only word");
    assert_eq!(w.next_word(), None, "after it");
}

/// Nothing
#[test]
fn case_03() {
    assert_eq!(Words { text: "" }.next_word(), None, "an empty text");
    assert_eq!(Words { text: "   " }.next_word(), None, "only spaces");
}

/// Words outlive the tokenizer
#[test]
fn case_04() {
    let text = String::from("keep these");
    let (first, second) = {
        let mut w = Words { text: &text };
        (w.next_word(), w.next_word())
    };
    assert_eq!((first, second), (Some("keep"), Some("these")), "words kept after Words is gone");
}
