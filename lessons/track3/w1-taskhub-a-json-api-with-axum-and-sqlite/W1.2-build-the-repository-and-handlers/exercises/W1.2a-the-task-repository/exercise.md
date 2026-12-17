# The task repository

Implement TaskRepo with create, get, list(done: Option<bool>, page: u32, per_page: u32) returning (Vec<Task>, total), update_done and delete, over an in-memory SQLite connection. Test pagination and filtering.

Write the same repository over a Vec here first, so the tests can check the paging and filtering rules without SQLite. Then, in your own project, write it over rusqlite with the same methods, and your own tests.

Specification:
- struct Task and the fields of struct TaskRepo are written for you.
- TaskRepo::new() -> TaskRepo starts empty.
- create(&mut self, title: &str) -> Task adds a task that isn't done, with an id no other task has, and returns it.
- get(&self, id: i64) -> Option<Task>.
- list(&self, done: Option<bool>, page: u32, per_page: u32) -> (Vec<Task>, usize) returns one page of the tasks, in the order they were created, and the total. Some(true) or Some(false) keeps only the tasks with that done value; None keeps them all. Pages count from 1. The total is the number of tasks that match the filter on every page together.
- update_done(&mut self, id: i64, done: bool) -> bool and delete(&mut self, id: i64) -> bool return true if a task had that id.

Examples:
- With 25 tasks, list(None, 2, 10) returns tasks 11 to 20 and a total of 25.
- If every fifth task is done, list(Some(true), 1, 10) returns 5 tasks and a total of 5.

Edge cases: a page past the end gives an empty Vec and the right total. Deleting the same task twice returns true, then false.

## Hints

- Here: filter first, then skip((page - 1) * per_page) and take(per_page).
- In your project: LIMIT ?1 OFFSET ?2 with offset = (page - 1) * per_page.
- Build the WHERE clause from a fixed set of strings, never from user text: WHERE (?1 IS NULL OR done = ?1).
- SELECT COUNT(*) with the same filter gives the total.

## Explanation

The (?1 IS NULL OR done = ?1) trick keeps one fixed, parameterised query for both filtered and unfiltered lists, so no SQL is ever built from user input. optional() turns "no rows" into None instead of an error.

## Checklist

- Implement TaskRepo with create, get, list(done: Option<bool>, page: u32, per_page: u32) returning (Vec<Task>, total), update_done and delete, over an in-memory SQLite connection
- The total counts every matching task, not only those on the page
- A page past the end gives an empty list and the right total
- Test pagination and filtering
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
