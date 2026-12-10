//! Hidden tests for exercise 11.3c, "Practice: A CSV line parser, tested from the outside".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Plain fields
#[test]
fn case_01() {
    assert_eq!(parse_csv_line("a,b,c"), vec!["a", "b", "c"]);
}

/// Quoted comma
#[test]
fn case_02() {
    assert_eq!(parse_csv_line("tea,\"1,50\",jam"), vec!["tea", "1,50", "jam"]);
}

/// Escaped quotes
#[test]
fn case_03() {
    assert_eq!(parse_csv_line("\"say \"\"hi\"\"\""), vec!["say \"hi\""]);
}

/// Empty fields
#[test]
fn case_04() {
    assert_eq!(parse_csv_line(""), vec![""]);
    assert_eq!(parse_csv_line("a,"), vec!["a", ""]);
    assert_eq!(parse_csv_line(",,"), vec!["", "", ""]);
}
