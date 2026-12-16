//! Hidden tests for exercise A8.2a, "A tiny key-value server".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// SET and GET
#[test]
fn case_01() {
    let db = Db::default();
    assert_eq!(execute(&db, "SET lang rust"), "OK", "the reply to SET lang rust");
    assert_eq!(execute(&db, "GET lang"), "rust", "the reply to GET lang after SET lang rust");
    assert_eq!(execute(&db, "SET lang go"), "OK", "the reply to a second SET of the same key");
    assert_eq!(execute(&db, "GET lang"), "go", "the reply to GET lang after SET lang go");
}

/// A missing key
#[test]
fn case_02() {
    let db = Db::default();
    assert_eq!(execute(&db, "GET nothing"), "NOT_FOUND", "the reply to GET of a missing key");
    assert_eq!(execute(&db, "DEL nothing"), "NOT_FOUND", "the reply to DEL of a missing key");
}

/// DEL
#[test]
fn case_03() {
    let db = Db::default();
    execute(&db, "SET a 1");
    execute(&db, "SET b 2");
    assert_eq!(execute(&db, "DEL a"), "OK", "the reply to DEL a after SET a 1");
    assert_eq!(execute(&db, "GET a"), "NOT_FOUND", "the reply to GET a after DEL a");
    assert_eq!(execute(&db, "GET b"), "2", "the reply to GET b after DEL a");
}

/// Unknown and incomplete commands
#[test]
fn case_04() {
    let db = Db::default();
    execute(&db, "SET a 1");
    for line in ["", "   ", "HELLO", "GET", "DEL", "SET", "SET a", "RENAME a b"] {
        let reply = execute(&db, line);
        assert!(reply.starts_with("ERR"), "the reply to {line:?} should start with ERR, but it is {reply:?}");
    }
    assert_eq!(execute(&db, "GET a"), "1", "the reply to GET a: the commands that failed should change nothing");
}

/// Spaces and shared data
#[test]
fn case_05() {
    let db = Db::default();
    let other_client = Arc::clone(&db);
    assert_eq!(execute(&db, "  SET   lang  rust \n"), "OK", "the reply to SET with extra spaces and a newline");
    assert_eq!(execute(&other_client, "GET lang\r\n"), "rust", "the reply to another client's GET lang");
}
