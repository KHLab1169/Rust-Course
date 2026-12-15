//! Hidden tests for exercise A12.3b, "Expose Rust to C".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn count(text: &[u8]) -> usize {
    let c = std::ffi::CString::new(text.to_vec()).unwrap();
    // SAFETY: c is a valid NUL-terminated string for the whole call.
    unsafe { word_count(c.as_ptr()) }
}

/// Words
#[test]
fn case_01() {
    assert_eq!(count(b"one two  three"), 3, "word_count(\"one two  three\")");
    assert_eq!(count(b"  padded\tand\nnewlines "), 3, "words separated by tabs and newlines");
}

/// A null pointer
#[test]
fn case_02() {
    // SAFETY: word_count accepts a null pointer.
    assert_eq!(unsafe { word_count(std::ptr::null()) }, 0, "word_count of a null pointer");
}

/// No words
#[test]
fn case_03() {
    assert_eq!(count(b""), 0, "word_count of an empty string");
    assert_eq!(count(b"   "), 0, "word_count of spaces only");
}

/// Invalid UTF-8
#[test]
fn case_04() {
    assert_eq!(count(b"caf\xff ok"), 2, "word_count of two words, one with an invalid byte");
}
