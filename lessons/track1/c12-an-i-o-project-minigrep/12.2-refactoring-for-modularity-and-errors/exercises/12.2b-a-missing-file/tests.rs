//! Hidden tests for exercise 12.2b, "A missing file".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn config(query: &str, file_path: &str) -> Config {
    Config { query: query.to_string(), file_path: file_path.to_string() }
}

/// Names the missing file
#[test]
fn case_01() {
    let Err(e) = run(config("x", "no_such_file.txt")) else {
        panic!("run with a missing file should return an Err");
    };
    let text = e.to_string();
    assert!(text.contains("no_such_file.txt"), "the error should name the file, got: {text}");
}

/// Keeps the original reason
#[test]
fn case_02() {
    let Err(e) = run(config("x", "no_such_file.txt")) else {
        panic!("run with a missing file should return an Err");
    };
    let text = e.to_string();
    let reason = std::fs::read_to_string("no_such_file.txt").unwrap_err().to_string();
    assert!(text.contains(&reason), "the error should still include {reason:?}, got: {text}");
}

/// A file that exists
#[test]
fn case_03() {
    let path = std::env::temp_dir().join(format!("rs_course_12_2b_{}.txt", std::process::id()));
    std::fs::write(&path, "a frog\na toad\n").unwrap();
    let result = run(config("frog", &path.to_string_lossy()));
    assert!(result.is_ok(), "run with a readable file should return Ok");
}
