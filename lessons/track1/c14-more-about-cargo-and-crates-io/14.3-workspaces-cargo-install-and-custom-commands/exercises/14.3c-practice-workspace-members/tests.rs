//! Hidden tests for exercise 14.3c, "Practice: Workspace members".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One line
#[test]
fn case_01() {
    assert_eq!(workspace_members("[workspace]\nmembers = [\"adder\", \"add_one\"]\n"), vec!["adder", "add_one"]);
}

/// Several lines
#[test]
fn case_02() {
    let toml = "[workspace]\nresolver = \"3\"\nmembers = [\n    \"core\",\n    \"cli\",\n]\n\n[workspace.dependencies]\nserde = \"1\"\n";
    assert_eq!(workspace_members(toml), vec!["core", "cli"]);
}

/// No workspace
#[test]
fn case_03() {
    assert!(workspace_members("[package]\nname = \"x\"\n").is_empty());
    assert!(workspace_members("[package]\nmembers = [\"a\"]\n[workspace]\n").is_empty(), "members outside [workspace] don't count");
    assert!(workspace_members("[workspace]\nresolver = \"2\"\n\n[package.metadata]\nmembers = [\"x\"]\n").is_empty(), "members in a later section don't count");
}
