//! Hidden tests for exercise A3.3b, "Owned or borrowed for threads".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn join_all(names: &[&str]) -> Vec<usize> {
    spawn_all(names).into_iter().map(|h| h.join().unwrap()).collect()
}

/// Lengths in order
#[test]
fn case_01() {
    assert_eq!(join_all(&["ada", "grace"]), vec![3, 5], "the joined results of spawn_all for ada, grace");
    assert_eq!(join_all(&["a", "bcd", "ef"]), vec![1, 3, 2], "the joined results of spawn_all for a, bcd, ef");
}

/// Names from a String that goes away
#[test]
fn case_02() {
    let handles = {
        let text = String::from("short longer");
        let names: Vec<&str> = text.split(' ').collect();
        spawn_all(&names)
    };
    let lens: Vec<usize> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(lens, vec![5, 6], "results joined after the names' String was dropped");
}

/// Bytes, and no names
#[test]
fn case_03() {
    assert_eq!(join_all(&["é"]), vec![2], "the length of \"é\" in bytes");
    assert!(spawn_all(&[]).is_empty(), "spawn_all of no names");
}
