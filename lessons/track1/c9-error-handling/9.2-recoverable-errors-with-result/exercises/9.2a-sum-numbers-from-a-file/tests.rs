//! Hidden tests for exercise 9.2a, "Sum numbers from a file".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn file_with(name: &str, contents: &str) -> String {
    let path = std::env::temp_dir().join(format!("rs_course_9_2a_{}_{name}.txt", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    path.to_string_lossy().into_owned()
}

/// Numbers and a blank line
#[test]
fn case_01() {
    let path = file_with("nums", "10\n20\n\n12\n");
    assert_eq!(sum_file(&path).ok(), Some(42), "sum_file of 10, 20, a blank line and 12");
}

/// Spaces around a number
#[test]
fn case_02() {
    let path = file_with("spaces", " 5 \n-2\n");
    assert_eq!(sum_file(&path).ok(), Some(3), "sum_file of \" 5 \" and -2");
}

/// An empty file
#[test]
fn case_03() {
    let path = file_with("empty", "");
    assert_eq!(sum_file(&path).ok(), Some(0), "sum_file of an empty file");
}

/// A bad line is an error
#[test]
fn case_04() {
    let path = file_with("bad", "10\nabc\n5\n");
    assert!(sum_file(&path).is_err(), "sum_file of a file with the line abc should be an Err");
}

/// A missing file is an error
#[test]
fn case_05() {
    assert!(sum_file("no/such/file.txt").is_err(), "sum_file of a file that doesn't exist should be an Err");
}
