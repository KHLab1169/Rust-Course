//! Hidden tests for exercise A15.3a, "A safe query builder".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Columns, one filter and a limit
#[test]
fn case_01() {
    let (sql, params) = build_select("staff", &["name", "hours"], &[("team", "floor")], Some(5)).unwrap();
    assert_eq!(sql, "SELECT name, hours FROM staff WHERE team = ?1 LIMIT 5");
    assert_eq!(params, vec!["floor"]);
}

/// Star, no filters, no limit
#[test]
fn case_02() {
    assert_eq!(build_select("shifts", &[], &[], None), Ok(("SELECT * FROM shifts".to_string(), vec![])));
    assert_eq!(build_select("shifts", &[], &[], Some(1)).unwrap().0, "SELECT * FROM shifts LIMIT 1");
}

/// Several filters are numbered and joined with AND
#[test]
fn case_03() {
    let (sql, params) = build_select("staff", &["id"], &[("team", "floor"), ("name", "Ada"), ("role", "lead")], None).unwrap();
    assert_eq!(sql, "SELECT id FROM staff WHERE team = ?1 AND name = ?2 AND role = ?3");
    assert_eq!(params, vec!["floor", "Ada", "lead"]);
}

/// Values never reach the SQL text
#[test]
fn case_04() {
    let evil = "x'; DROP TABLE staff;--";
    let (sql, params) = build_select("staff", &[], &[("name", evil)], None).unwrap();
    assert_eq!(sql, "SELECT * FROM staff WHERE name = ?1");
    assert_eq!(params, vec![evil]);
    assert!(!sql.contains("DROP"));
}

/// Identifiers are validated
#[test]
fn case_05() {
    assert_eq!(build_select("staff; DROP TABLE x", &[], &[], None), Err("invalid identifier: \"staff; DROP TABLE x\"".to_string()));
    assert!(build_select("staff", &["name", "hours--"], &[], None).is_err());
    assert!(build_select("staff", &[], &[("team = 1 OR 1", "x")], None).is_err());
    assert!(build_select("", &[], &[], None).is_err());
    assert!(build_select("1staff", &[], &[], None).is_err(), "a name cannot start with a digit");
    assert!(build_select("staff_2024", &["first_name"], &[], None).is_ok());
}
