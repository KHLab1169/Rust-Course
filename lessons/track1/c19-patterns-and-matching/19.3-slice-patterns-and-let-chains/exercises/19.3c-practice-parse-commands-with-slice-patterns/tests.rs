//! Hidden tests for exercise 19.3c, "Practice: Parse commands with slice patterns".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Add
#[test]
fn case_01() {
    assert_eq!(parse_command("add tea 3"), Ok(Command::Add { name: "tea".into(), qty: 3 }));
    assert_eq!(parse_command("add jam"), Ok(Command::Add { name: "jam".into(), qty: 1 }));
}

/// Other commands
#[test]
fn case_02() {
    assert_eq!(parse_command("remove tea"), Ok(Command::Remove("tea".into())));
    assert_eq!(parse_command(" list "), Ok(Command::List));
    assert_eq!(parse_command("help"), Ok(Command::Help));
    assert_eq!(parse_command("   "), Ok(Command::Help));
}

/// Bad quantity
#[test]
fn case_03() {
    assert_eq!(parse_command("add tea 0"), Err("bad quantity: 0".into()));
    assert_eq!(parse_command("add tea lots"), Err("bad quantity: lots".into()));
}

/// Unknown
#[test]
fn case_04() {
    assert_eq!(parse_command("remove"), Err("unknown command: remove".into()));
    assert_eq!(parse_command(" fly away "), Err("unknown command: fly away".into()));
}
