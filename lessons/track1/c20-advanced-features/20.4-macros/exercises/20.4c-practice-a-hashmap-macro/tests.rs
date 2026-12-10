//! Hidden tests for exercise 20.4c, "Practice: A hashmap! macro".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Pairs
#[test]
fn case_01() {
    let m = hashmap!{ "tea" => 3, "jam" => 1 };
    assert_eq!(m.len(), 2);
    assert_eq!(m["tea"], 3);
}

/// Empty and trailing comma
#[test]
fn case_02() {
    let e: std::collections::HashMap<i32, i32> = hashmap!{};
    assert!(e.is_empty());
    let m = hashmap!{ 1 => "one", 2 => "two", };
    assert_eq!(m[&2], "two");
}

/// Evaluated once
#[test]
fn case_03() {
    let mut calls = 0;
    let mut next = || { calls += 1; calls };
    let m = hashmap!{ "a" => next(), "b" => next() };
    assert_eq!(calls, 2);
    assert_eq!((m["a"], m["b"]), (1, 2));
}
