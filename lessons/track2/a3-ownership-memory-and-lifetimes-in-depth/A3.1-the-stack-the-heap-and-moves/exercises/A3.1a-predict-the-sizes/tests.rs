//! Hidden tests for exercise A3.1a, "Predict the sizes".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A tuple
#[test]
fn case_01() {
    assert!(predicted()[0] == size_of::<(u8, u32)>(), "your prediction for (u8, u32) is {} bytes, and that isn't its size: a u32 starts at a multiple of 4", predicted()[0]);
}

/// An array
#[test]
fn case_02() {
    assert!(predicted()[1] == size_of::<[u16; 5]>(), "your prediction for [u16; 5] is {} bytes, and that isn't its size: an array has no gaps between its items", predicted()[1]);
}

/// An optional reference
#[test]
fn case_03() {
    assert!(predicted()[2] == size_of::<Option<&i32>>(), "your prediction for Option<&i32> is {} bytes, and that isn't its size: a reference is never null, so None can use that value", predicted()[2]);
}

/// A result
#[test]
fn case_04() {
    assert!(predicted()[3] == size_of::<Result<u32, u8>>(), "your prediction for Result<u32, u8> is {} bytes, and that isn't its size: it needs room for the larger value and for a tag that says Ok or Err", predicted()[3]);
}

/// A struct
#[test]
fn case_05() {
    assert!(predicted()[4] == size_of::<S>(), "your prediction for S is {} bytes, and that isn't its size: Rust may put the fields in another order to save space", predicted()[4]);
}
