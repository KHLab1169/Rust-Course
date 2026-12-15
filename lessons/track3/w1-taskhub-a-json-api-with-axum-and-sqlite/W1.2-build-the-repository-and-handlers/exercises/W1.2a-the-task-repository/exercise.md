# The task repository

Implement TaskRepo with create, get, list(done: Option<bool>, page: u32, per_page: u32) returning (Vec<Task>, total), update_done and delete, over an in-memory SQLite connection. Test pagination and filtering.

## Hints

- LIMIT ?1 OFFSET ?2 with offset = (page - 1) * per_page.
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
