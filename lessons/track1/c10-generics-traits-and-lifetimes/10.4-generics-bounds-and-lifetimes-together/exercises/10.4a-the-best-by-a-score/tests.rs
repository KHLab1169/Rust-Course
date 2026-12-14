//! Hidden tests for exercise 10.4a, "The best by a score".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn name_of(p: Option<&Person>) -> &'static str {
    match p {
        Some(p) => p.name,
        None => "nobody",
    }
}

/// The longest word
#[test]
fn case_01() {
    assert_eq!(best(&["ox", "giraffe", "cat"]), Some(&"giraffe"), "best(&[\"ox\", \"giraffe\", \"cat\"])");
}

/// The oldest person
#[test]
fn case_02() {
    let people = [Person { name: "Ada", age: 36 }, Person { name: "Grace", age: 85 }, Person { name: "Linus", age: 56 }];
    assert_eq!(name_of(best(&people)), "Grace", "the oldest of Ada, Grace and Linus");
}

/// A tie keeps the first
#[test]
fn case_03() {
    assert_eq!(best(&["ab", "cd"]), Some(&"ab"), "best(&[\"ab\", \"cd\"])");
}

/// Empty
#[test]
fn case_04() {
    let none: [&str; 0] = [];
    assert_eq!(best(&none), None, "best of an empty slice");
}
