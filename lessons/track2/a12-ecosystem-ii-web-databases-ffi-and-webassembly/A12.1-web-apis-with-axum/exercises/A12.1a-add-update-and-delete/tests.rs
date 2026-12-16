//! Hidden tests for exercise A12.1a, "Add update and delete".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn note(id: u32, text: &str) -> Note {
    Note { id, text: text.to_string() }
}

fn three() -> Vec<Note> {
    vec![note(5, "a"), note(2, "b"), note(9, "c")]
}

/// Update
#[test]
fn case_01() {
    let mut notes = three();
    assert_eq!(update(&mut notes, 2, "new".into()), Some(note(2, "new")), "what update of note 2 returns");
    assert_eq!(notes, [note(5, "a"), note(2, "new"), note(9, "c")], "the notes after the update of note 2");
}

/// Update of a missing note
#[test]
fn case_02() {
    let mut notes = three();
    assert_eq!(update(&mut notes, 1, "new".into()), None, "what update of note 1 returns, when the ids are 5, 2 and 9");
    assert_eq!(notes, three(), "the notes after the update of a missing note");
}

/// Remove
#[test]
fn case_03() {
    let mut notes = three();
    assert!(remove(&mut notes, 5), "removing note 5 should return true");
    assert_eq!(notes, [note(2, "b"), note(9, "c")], "the notes after removing note 5");
    assert!(!remove(&mut notes, 5), "removing note 5 a second time should return false");
    assert_eq!(notes, [note(2, "b"), note(9, "c")], "the notes after removing note 5 twice");
}
