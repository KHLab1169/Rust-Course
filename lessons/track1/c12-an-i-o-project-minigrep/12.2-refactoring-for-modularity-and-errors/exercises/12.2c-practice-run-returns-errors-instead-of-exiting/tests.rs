//! Hidden tests for exercise 12.2c, "Practice: Run returns errors instead of exiting".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Finds lines
#[test]
fn case_01() {
    let path = std::env::temp_dir().join("rs_course_12_2_pets.txt");
    std::fs::write(&path, "a cat\na dog\ncatalogue").unwrap();
    let c = Config { query: "cat".into(), file_path: path.to_string_lossy().into_owned() };
    assert_eq!(run(&c), Ok(vec!["a cat".to_string(), "catalogue".to_string()]));
}

/// Read error
#[test]
fn case_02() {
    let c = Config { query: "x".into(), file_path: "/no/such/dir/missing.txt".into() };
    let out = run(&c);
    assert!(matches!(&out, Err(m) if m.starts_with("could not read /no/such/dir/missing.txt: ")), "run gave {out:?}");
}

/// No matches
#[test]
fn case_03() {
    let path = std::env::temp_dir().join("rs_course_12_2_ab.txt");
    std::fs::write(&path, "a\nb").unwrap();
    let c = Config { query: "zebra".into(), file_path: path.to_string_lossy().into_owned() };
    assert_eq!(run(&c), Ok(vec![]));
}
