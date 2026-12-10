//! Hidden tests for exercise 12.1c, "Practice: Build a Config from arguments".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Query and file
#[test]
fn case_01() {
    let args: Vec<String> = ["minigrep", "to", "poem.txt"].map(String::from).to_vec();
    assert_eq!(Config::build(&args), Ok(Config { query: "to".into(), file_path: "poem.txt".into(), ignore_case: false }));
}

/// Ignore case flag
#[test]
fn case_02() {
    let args: Vec<String> = ["minigrep", "to", "poem.txt", "-i"].map(String::from).to_vec();
    assert!(Config::build(&args).unwrap().ignore_case);
}

/// Missing arguments
#[test]
fn case_03() {
    for n in 1..3 {
        let args: Vec<String> = ["minigrep", "to"][..n].iter().map(|s| s.to_string()).collect();
        assert_eq!(Config::build(&args), Err("not enough arguments".to_string()), "with {n} argument(s)");
    }
}

/// Unknown option
#[test]
fn case_04() {
    let args: Vec<String> = ["minigrep", "to", "poem.txt", "-x"].map(String::from).to_vec();
    assert_eq!(Config::build(&args), Err("unknown option: -x".to_string()));
}
