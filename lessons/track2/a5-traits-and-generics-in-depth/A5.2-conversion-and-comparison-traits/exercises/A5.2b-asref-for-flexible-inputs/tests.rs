//! Hidden tests for exercise A5.2b, "AsRef for flexible inputs".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn temp_file(name: &str, text: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("count_lines_{}_{name}.txt", std::process::id()));
    fs::write(&p, text).unwrap();
    p
}

/// &str, String and PathBuf
#[test]
fn case_01() {
    let p = temp_file("three", "a\nb\nc\n");
    let s: String = p.to_str().unwrap().to_string();
    assert_eq!(count_lines(&p).unwrap(), 3, "count_lines(&PathBuf)");
    assert_eq!(count_lines(s.as_str()).unwrap(), 3, "count_lines(&str)");
    assert_eq!(count_lines(s).unwrap(), 3, "count_lines(String)");
    fs::remove_file(&p).unwrap();
}

/// No newline at the end
#[test]
fn case_02() {
    let p = temp_file("two", "a\nb");
    assert_eq!(count_lines(&p).unwrap(), 2, "a file containing a, newline, b");
    fs::remove_file(&p).unwrap();
}

/// An empty file
#[test]
fn case_03() {
    let p = temp_file("empty", "");
    assert_eq!(count_lines(&p).unwrap(), 0, "an empty file");
    fs::remove_file(&p).unwrap();
}

/// A missing file
#[test]
fn case_04() {
    let p = std::env::temp_dir().join("count_lines_definitely_missing.txt");
    let err = count_lines(&p).expect_err("count_lines on a missing file should be an Err");
    assert_eq!(err.kind(), io::ErrorKind::NotFound, "the kind of error for a missing file");
}
