//! Hidden tests for exercise 8.3a, "Department directory".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn sample() -> HashMap<String, Vec<String>> {
    build(&["Add Sally to Engineering", "Add Amir to Sales", "Add Bob to Engineering"])
}

/// People per department
#[test]
fn case_01() {
    let dir = sample();
    assert_eq!(dir.len(), 2, "the number of departments");
    assert_eq!(dir["Engineering"], vec!["Sally", "Bob"], "Engineering, in the order they were added");
    assert_eq!(dir["Sales"], vec!["Amir"], "Sales");
}

/// The sorted listing
#[test]
fn case_02() {
    assert_eq!(listing(&sample()), vec!["Engineering: Bob, Sally", "Sales: Amir"], "listing");
}

/// Other commands are ignored
#[test]
fn case_03() {
    let dir = build(&["Remove Sally from Sales", "Add Ada to Research", "hello"]);
    assert_eq!(listing(&dir), vec!["Research: Ada"], "listing");
    assert!(build(&[]).is_empty(), "build(&[]) should be empty");
}
