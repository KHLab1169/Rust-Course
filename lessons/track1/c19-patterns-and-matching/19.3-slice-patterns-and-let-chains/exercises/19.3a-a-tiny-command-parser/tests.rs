//! Hidden tests for exercise 19.3a, "A tiny command parser".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Commands
#[test]
fn case_01() {
    assert_eq!(parse("add milk"), Ok(Command::Add("milk".into())), "parse(\"add milk\")");
    assert_eq!(parse("remove milk"), Ok(Command::Remove("milk".into())), "parse(\"remove milk\")");
    assert_eq!(parse("list"), Ok(Command::List), "parse(\"list\")");
    assert_eq!(parse("rename a b"), Ok(Command::Rename("a".into(), "b".into())), "parse(\"rename a b\")");
}

/// Extra spaces
#[test]
fn case_02() {
    assert_eq!(parse("  add   milk "), Ok(Command::Add("milk".into())), "parse(\"  add   milk \")");
}

/// Wrong number of words
#[test]
fn case_03() {
    assert_eq!(parse("add"), Err("wrong number of arguments for add".to_string()), "parse(\"add\")");
    assert_eq!(parse("list all"), Err("wrong number of arguments for list".to_string()), "parse(\"list all\")");
    assert_eq!(parse("rename a"), Err("wrong number of arguments for rename".to_string()), "parse(\"rename a\")");
}

/// Empty and unknown
#[test]
fn case_04() {
    assert_eq!(parse(""), Err("empty command".to_string()), "parse(\"\")");
    assert_eq!(parse("fly away"), Err("unknown command fly".to_string()), "parse(\"fly away\")");
}
