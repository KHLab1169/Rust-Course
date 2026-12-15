//! Hidden tests for exercise 20.3b, "Composing functions".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Compose numbers
#[test]
fn case_01() {
    let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
    assert_eq!(inc_then_double(3), 8, "compose(+1, *2) applied to 3");
    let double_then_inc = compose(|x: i32| x * 2, |x: i32| x + 1);
    assert_eq!(double_then_inc(3), 7, "compose(*2, +1) applied to 3");
}

/// Compose across types
#[test]
fn case_02() {
    let len_then_even = compose(|s: &str| s.len(), |n: usize| n % 2 == 0);
    assert!(len_then_even("four"), "compose(len, is even) on \"four\"");
    assert!(!len_then_even("odd"), "compose(len, is even) on \"odd\"");
}

/// Slugify
#[test]
fn case_03() {
    assert_eq!(slugify("  Hello Rust World  "), "hello-rust-world", "slugify(\"  Hello Rust World  \")");
    assert_eq!(slugify("Rust   is  fun"), "rust-is-fun", "slugify(\"Rust   is  fun\")");
}
