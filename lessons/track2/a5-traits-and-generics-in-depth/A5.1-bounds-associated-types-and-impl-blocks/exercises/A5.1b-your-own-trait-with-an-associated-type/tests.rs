//! Hidden tests for exercise A5.1b, "Your own trait with an associated type".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn user(name: &str) -> User {
    User { name: name.to_string() }
}

/// Ids from 1
#[test]
fn case_01() {
    let mut r = UserRepo::default();
    assert_eq!(r.add(user("Ada")), 1, "the first id");
    assert_eq!(r.add(user("Linus")), 2, "the second id");
    assert_eq!(r.get(&1), Some(&user("Ada")), "get(&1)");
    assert_eq!(r.get(&2), Some(&user("Linus")), "get(&2)");
}

/// Unknown ids
#[test]
fn case_02() {
    let mut r = UserRepo::default();
    r.add(user("x"));
    assert_eq!(r.get(&99), None, "get(&99)");
}

/// add_all
#[test]
fn case_03() {
    let mut r = UserRepo::default();
    r.add(user("first"));
    let ids = add_all(&mut r, vec![user("Ada"), user("Linus"), user("Grace")]);
    assert_eq!(ids, vec![2, 3, 4], "the ids from add_all after one user was already added");
    assert_eq!(r.get(&ids[2]), Some(&user("Grace")), "the user stored under the last id");
    assert!(add_all(&mut r, vec![]).is_empty(), "add_all of no users");
}

/// add_all works for any Repository
#[test]
fn case_04() {
    #[derive(Default)]
    struct Words(Vec<String>);
    impl Repository for Words {
        type Item = String;
        type Id = usize;
        fn get(&self, id: &usize) -> Option<&String> {
            self.0.get(*id)
        }
        fn add(&mut self, item: String) -> usize {
            self.0.push(item);
            self.0.len() - 1
        }
    }
    let mut w = Words::default();
    assert_eq!(add_all(&mut w, vec!["a".into(), "b".into()]), vec![0, 1], "add_all on another Repository");
}
