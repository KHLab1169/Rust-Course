//! Hidden tests for exercise 12.4b, "A flag beats the variable".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn build(v: &[&str], env_ignore: bool) -> Result<Config, &'static str> {
    Config::build(&args(v), env_ignore)
}

/// Flag first
#[test]
fn case_01() {
    let c = build(&["mg", "-i", "to", "poem.txt"], false).expect("should be Ok");
    assert_eq!((c.query.as_str(), c.file_path.as_str(), c.ignore_case), ("to", "poem.txt", true), "for mg -i to poem.txt");
}

/// Long flag at the end
#[test]
fn case_02() {
    let c = build(&["mg", "to", "poem.txt", "--ignore-case"], false).expect("should be Ok");
    assert_eq!((c.query.as_str(), c.file_path.as_str(), c.ignore_case), ("to", "poem.txt", true), "for mg to poem.txt --ignore-case");
}

/// No flag
#[test]
fn case_03() {
    assert!(!build(&["mg", "to", "poem.txt"], false).unwrap().ignore_case, "no flag and env_ignore false");
}

/// The environment turns it on too
#[test]
fn case_04() {
    assert!(build(&["mg", "to", "poem.txt"], true).unwrap().ignore_case, "no flag but env_ignore true");
}

/// Not enough arguments
#[test]
fn case_05() {
    assert_eq!(build(&["mg", "-i", "to"], false).err(), Some("usage: minigrep [-i] QUERY FILE"), "for mg -i to");
    assert!(build(&["mg"], false).is_err(), "for mg alone");
}
