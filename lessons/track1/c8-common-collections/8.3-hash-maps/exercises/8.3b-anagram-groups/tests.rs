//! Hidden tests for exercise 8.3b, "Anagram groups".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn sorted_groups(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups = group_anagrams(words);
    for g in &mut groups {
        g.sort();
    }
    groups.sort();
    groups
}

/// Three groups
#[test]
fn case_01() {
    assert_eq!(
        sorted_groups(&["listen", "silent", "enlist", "rust", "trust"]),
        vec![vec!["enlist", "listen", "silent"], vec!["rust"], vec!["trust"]],
        "the groups, sorted"
    );
}

/// Same length, different letters
#[test]
fn case_02() {
    assert_eq!(sorted_groups(&["google", "listen"]), vec![vec!["google"], vec!["listen"]], "the groups, sorted");
}

/// Ignores case
#[test]
fn case_03() {
    assert_eq!(sorted_groups(&["Listen", "silent"]), vec![vec!["Listen", "silent"]], "the groups, sorted");
}

/// Empty
#[test]
fn case_04() {
    assert!(group_anagrams(&[]).is_empty(), "group_anagrams(&[]) should be empty");
}
