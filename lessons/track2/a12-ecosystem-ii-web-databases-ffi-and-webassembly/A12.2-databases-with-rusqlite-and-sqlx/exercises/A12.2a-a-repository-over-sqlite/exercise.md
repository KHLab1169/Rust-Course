# A repository over SQLite

Write a BugRepo struct wrapping a Connection with add(title, severity) -> i64, by_severity(sev) -> Vec<Bug> and close(id) -> bool (sets a closed flag). Test it with an in-memory database.

## Hints

- Create the table in BugRepo::new, including closed INTEGER NOT NULL DEFAULT 0.
- conn.last_insert_rowid() gives the new id.
- execute returns the number of rows changed; close returns true when it is 1.

## Explanation

rusqlite converts SQLite integers to bool automatically. An in-memory database makes each test fast and isolated, and the AND closed = 0 condition makes close idempotent, a nice property to test.

## Checklist

- Write a BugRepo struct wrapping a Connection with add(title, severity) -> i64, by_severity(sev) -> Vec<Bug> and close(id) -> bool (sets a closed flag)
- Values go in as ? parameters, never with format!
- Closing a missing id, or the same bug twice, returns false
- Test it with an in-memory database
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
