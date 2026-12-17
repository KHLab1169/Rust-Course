//! Hidden tests for exercise W1.2a, "The task repository".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// 25 tasks, "task 1" to "task 25"; every fifth one is done.
fn repo() -> (TaskRepo, Vec<Task>) {
    let mut repo = TaskRepo::new();
    let mut created = Vec::new();
    for number in 1..=25 {
        let task = repo.create(&format!("task {number}"));
        if number % 5 == 0 {
            assert!(repo.update_done(task.id, true), "update_done should return true for task {number}, which was just created");
        }
        created.push(task);
    }
    (repo, created)
}

fn titles(tasks: &[Task]) -> Vec<String> {
    tasks.iter().map(|task| task.title.clone()).collect()
}

fn numbered(numbers: impl IntoIterator<Item = u32>) -> Vec<String> {
    numbers.into_iter().map(|number| format!("task {number}")).collect()
}

/// Create and get
#[test]
fn case_01() {
    let mut repo = TaskRepo::new();
    let first = repo.create("write tests");
    let second = repo.create("fix the build");
    assert_eq!((first.title.as_str(), first.done), ("write tests", false), "a new task has its title and isn't done");
    assert_ne!(first.id, second.id, "two tasks should get different ids");
    assert_eq!(repo.get(first.id), Some(first.clone()), "get(id) of the first task");
    assert_eq!(repo.get(second.id), Some(second.clone()), "get(id) of the second task");
    let unknown = first.id.max(second.id) + 100;
    assert_eq!(repo.get(unknown), None, "get of an id that was never given out");
}

/// The second page
#[test]
fn case_02() {
    let (repo, _) = repo();
    let (items, total) = repo.list(None, 2, 10);
    assert_eq!(titles(&items), numbered(11..=20), "list(None, 2, 10) with 25 tasks: the second page");
    assert_eq!(total, 25, "list(None, 2, 10) with 25 tasks: the total counts every task, not only this page");
}

/// The last page is shorter
#[test]
fn case_03() {
    let (repo, _) = repo();
    let (items, total) = repo.list(None, 3, 10);
    assert_eq!(titles(&items), numbered(21..=25), "list(None, 3, 10) with 25 tasks: the third page");
    assert_eq!(total, 25, "list(None, 3, 10) with 25 tasks: the total");
}

/// Only the done tasks
#[test]
fn case_04() {
    let (repo, _) = repo();
    let (items, total) = repo.list(Some(true), 1, 10);
    assert_eq!(titles(&items), numbered([5, 10, 15, 20, 25]), "list(Some(true), 1, 10): tasks 5, 10, 15, 20 and 25 are done");
    assert!(items.iter().all(|task| task.done), "list(Some(true), ..) should return tasks whose done is true");
    assert_eq!(total, 5, "list(Some(true), 1, 10): the total of done tasks");
}

/// The filter comes before the paging
#[test]
fn case_05() {
    let (repo, _) = repo();
    let (items, total) = repo.list(Some(false), 2, 10);
    assert_eq!(titles(&items), numbered([13, 14, 16, 17, 18, 19, 21, 22, 23, 24]), "list(Some(false), 2, 10): the 11th to 20th tasks that aren't done");
    assert_eq!(total, 20, "list(Some(false), 2, 10): the total of tasks that aren't done");
}

/// A page past the end
#[test]
fn case_06() {
    let (repo, _) = repo();
    let (items, total) = repo.list(None, 99, 10);
    assert!(items.is_empty(), "list(None, 99, 10) with 25 tasks should be an empty page, not {:?}", titles(&items));
    assert_eq!(total, 25, "list(None, 99, 10) with 25 tasks: the total is still 25");
}

/// Update a task
#[test]
fn case_07() {
    let (mut repo, created) = repo();
    let third = created[2].id;
    assert!(repo.update_done(third, true), "update_done(id, true) of task 3 should return true");
    assert_eq!(repo.get(third).map(|task| task.done), Some(true), "task 3 after update_done(id, true)");
    assert!(repo.update_done(third, false), "update_done(id, false) of task 3 should return true");
    assert_eq!(repo.get(third).map(|task| task.done), Some(false), "task 3 after update_done(id, false)");
    let unknown = created.iter().map(|task| task.id).max().unwrap() + 100;
    assert!(!repo.update_done(unknown, true), "update_done of an id that was never given out should return false");
}

/// Delete a task
#[test]
fn case_08() {
    let (mut repo, created) = repo();
    let seventh = created[6].id;
    assert!(repo.delete(seventh), "delete(id) of task 7 should return true");
    assert!(!repo.delete(seventh), "deleting task 7 a second time should return false");
    assert_eq!(repo.get(seventh), None, "get(id) of task 7 after deleting it");
    let (items, total) = repo.list(None, 1, 10);
    assert_eq!(titles(&items), numbered([1, 2, 3, 4, 5, 6, 8, 9, 10, 11]), "list(None, 1, 10) after deleting task 7");
    assert_eq!(total, 24, "the total after deleting one of 25 tasks");
}
